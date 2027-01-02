use super::readiness::wait_mask;
use crate::{SyscallResult, errno, guest::copy};
use nix::libc;
use std::{
    collections::BTreeMap,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const ADD: u16 = 1;
const DELETE: u16 = 2;
const ENABLE: u16 = 4;
const DISABLE: u16 = 8;
const ONESHOT: u16 = 16;
const CLEAR: u16 = 32;
const RECEIPT: u16 = 64;
const DISPATCH: u16 = 128;

const READ: i16 = -1;
const WRITE: i16 = -2;
const TIMER: i16 = -7;
const USER: i16 = -11;

type Key = (u64, i16);

struct Note {
    edge: Option<OwnedFd>,
    bytes: [u8; 64],
    flags: u16,
    enabled: bool,
    pending: bool,
    interval: Duration,
    deadline: Instant,
}

#[derive(Default)]
struct Queue {
    notes: BTreeMap<Key, Note>,
    cursor: Option<Key>,
}

static QUEUES: Mutex<BTreeMap<i32, Arc<Mutex<Queue>>>> = Mutex::new(BTreeMap::new());

fn error() -> i32 {
    errno::translate(nix::errno::Errno::last_raw())
}

pub fn kqueue() -> SyscallResult {
    let fd = unsafe { libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC) };

    if fd < 0 {
        return Err(error());
    }

    QUEUES.lock().unwrap().insert(fd, Arc::default());
    errno::from_linux(fd as u64)
}

fn wake(fd: i32) -> Result<(), i32> {
    if unsafe { libc::eventfd_write(fd, 1) } < 0 {
        return Err(error());
    }

    Ok(())
}

pub fn close(fd: i32) -> Result<(), i32> {
    let mut queues = QUEUES.lock().unwrap();

    if queues.remove(&fd).is_some() {
        return Ok(());
    }

    for (&queue, state) in queues.iter() {
        let mut state = state.lock().unwrap();
        let read = state.notes.remove(&(fd as u64, READ));
        let write = state.notes.remove(&(fd as u64, WRITE));

        if read.is_some() || write.is_some() {
            wake(queue)?;
        }
    }

    Ok(())
}

fn change(queue: &mut Queue, bytes: [u8; 64], flags: u16) -> Result<(), i32> {
    let id = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
    let filter = i16::from_ne_bytes(bytes[8..10].try_into().unwrap());
    let key = (id, filter);
    let fflags = u32::from_ne_bytes(bytes[12..16].try_into().unwrap());

    if flags & DELETE != 0 {
        return queue.notes.remove(&key).map(|_| ()).ok_or(libc::ENOENT);
    }

    if flags & ADD != 0 {
        let mut edge = None;
        let mut interval = Duration::ZERO;
        let now = Instant::now();

        match filter {
            READ | WRITE => {
                let fd = i32::try_from(id).map_err(|_| libc::EBADF)?;

                if unsafe { libc::fcntl(fd, libc::F_GETFD) } < 0 {
                    return Err(error());
                }

                if flags & CLEAR != 0 {
                    let poll = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };

                    if poll < 0 {
                        return Err(error());
                    }

                    edge = Some(unsafe { OwnedFd::from_raw_fd(poll) });
                    let interest = if filter == READ {
                        libc::EPOLLIN
                    } else {
                        libc::EPOLLOUT
                    };

                    let mut event = libc::epoll_event {
                        events: (interest | libc::EPOLLET) as u32,
                        u64: 0,
                    };

                    if unsafe { libc::epoll_ctl(poll, libc::EPOLL_CTL_ADD, fd, &mut event) } < 0 {
                        return Err(error());
                    }
                }
            }

            TIMER => {
                let data = i64::from_ne_bytes(bytes[16..24].try_into().unwrap());

                if data < 0 {
                    return Err(errno::EINVAL);
                }

                let unit = match fflags {
                    0 => 1_000_000,
                    1 => 1_000_000_000,
                    2 => 1000,
                    4 => 1,
                    _ => return Err(errno::EINVAL),
                };

                interval = Duration::from_nanos(
                    (data as u64).checked_mul(unit).ok_or(errno::EINVAL)?.max(1),
                );
            }

            USER => (),
            _ => return Err(errno::EINVAL),
        }

        let deadline = now.checked_add(interval).ok_or(errno::EINVAL)?;
        let pending = queue.notes.get(&key).is_some_and(|note| note.pending);

        queue.notes.insert(
            key,
            Note {
                edge,
                bytes,
                flags: flags & (ONESHOT | CLEAR | DISPATCH),
                enabled: true,
                pending,
                interval,
                deadline,
            },
        );
    }

    let note = queue.notes.get_mut(&key).ok_or(libc::ENOENT)?;

    if flags & DISABLE != 0 {
        note.enabled = false
    }

    if flags & ENABLE != 0 {
        note.enabled = true
    }

    if filter == USER {
        note.pending |= fflags & 0x01000000 != 0;

        let old = u32::from_ne_bytes(note.bytes[12..16].try_into().unwrap()) & 0xffffff;
        let value = fflags & 0xffffff;

        let result = match fflags >> 30 {
            1 => old & value,
            2 => old | value,
            3 => value,
            _ => old,
        };

        note.bytes[12..16].copy_from_slice(&result.to_ne_bytes());
    }

    Ok(())
}

fn output(address: u64, size: usize, mut bytes: [u8; 64], flags: u16, data: i64) -> SyscallResult {
    bytes[10..12].copy_from_slice(&flags.to_ne_bytes());
    bytes[16..24].copy_from_slice(&data.to_ne_bytes());

    copy(address, &mut bytes[..size], true)
}

pub fn kevent(args: [u64; 6], saved: &libc::sigset_t, size: usize) -> SyscallResult {
    let [descriptor, changes, count, events, capacity, timeout] = args;
    let fd = descriptor as i32;

    let state = QUEUES
        .lock()
        .unwrap()
        .get(&fd)
        .cloned()
        .ok_or(libc::EBADF)?;

    let count = count as i32;
    let capacity = capacity as i32;

    if count < 0 || capacity < 0 {
        return Err(errno::EINVAL);
    }

    let mask = wait_mask(0, saved)?;
    let limit = if timeout == 0 {
        None
    } else {
        let mut bytes = [0; 16];
        copy(timeout, &mut bytes, false)?;
        let seconds = i64::from_ne_bytes(bytes[..8].try_into().unwrap());
        let nanos = i64::from_ne_bytes(bytes[8..].try_into().unwrap());

        if seconds < 0 || !(0..1_000_000_000).contains(&nanos) {
            return Err(errno::EINVAL);
        }

        Some(
            Instant::now()
                .checked_add(Duration::new(seconds as u64, nanos as u32))
                .ok_or(errno::EINVAL)?,
        )
    };

    let mut queue = state.lock().unwrap();
    let mut written = 0;

    if count > 0 {
        wake(fd)?
    }

    for index in 0..count {
        let mut bytes = [0; 64];
        copy(
            changes.wrapping_add(index as u64 * size as u64),
            &mut bytes[..size],
            false,
        )?;

        let flags = u16::from_ne_bytes(bytes[10..12].try_into().unwrap());
        let result = change(&mut queue, bytes, flags);

        if result.is_err() || flags & RECEIPT != 0 {
            if written == capacity {
                result?;
                break;
            }

            output(
                events.wrapping_add(written as u64 * size as u64),
                size,
                bytes,
                0x4000,
                result.err().unwrap_or(0) as i64,
            )?;
            written += 1;
        }
    }

    if written > 0 || capacity == 0 {
        return errno::from_linux(written as u64);
    }

    loop {
        let mut descriptors = vec![libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        }];
        let mut keys = Vec::new();
        let mut until = limit;
        let now = Instant::now();

        for (&key, note) in &queue.notes {
            if !note.enabled {
                continue;
            }

            match key.1 {
                TIMER => until = Some(until.map_or(note.deadline, |end| end.min(note.deadline))),
                USER if note.pending => until = Some(now),
                READ | WRITE => {
                    let events = if note.edge.is_some() || key.1 == READ {
                        libc::POLLIN
                    } else {
                        libc::POLLOUT
                    };

                    descriptors.push(libc::pollfd {
                        fd: note.edge.as_ref().map_or(key.0 as i32, AsRawFd::as_raw_fd),
                        events,
                        revents: 0,
                    });
                    keys.push(key);
                }

                _ => (),
            }
        }

        let duration = until.map(|end| end.saturating_duration_since(Instant::now()));
        let time = duration.map(|d| libc::timespec {
            tv_sec: d.as_secs() as i64,
            tv_nsec: d.subsec_nanos() as i64,
        });
        drop(queue);

        if unsafe {
            libc::syscall(
                libc::SYS_ppoll,
                descriptors.as_mut_ptr(),
                descriptors.len(),
                time.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
                &mask,
                8usize,
            )
        } < 0
        {
            return Err(error());
        }

        queue = state.lock().unwrap();

        if descriptors[0].revents != 0 {
            let mut value = 0;
            if unsafe { libc::eventfd_read(fd, &mut value) } < 0
                && nix::errno::Errno::last_raw() != libc::EAGAIN
            {
                return Err(error());
            }

            continue;
        }

        let ready: BTreeMap<_, _> = keys
            .into_iter()
            .zip(descriptors[1..].iter().map(|p| p.revents))
            .collect();

        let now = Instant::now();
        let mut keys: Vec<_> = queue.notes.keys().copied().collect();

        if let Some(cursor) = queue.cursor {
            let start = keys.partition_point(|key| *key <= cursor);
            keys.rotate_left(start);
        }

        for key in keys {
            let note = queue.notes.get_mut(&key).unwrap();

            if !note.enabled {
                continue;
            }

            let mut flags = note.flags;

            if key.1 == TIMER {
                flags |= CLEAR;
            }

            let data = match key.1 {
                USER if note.pending => i64::from_ne_bytes(note.bytes[16..24].try_into().unwrap()),
                TIMER if now >= note.deadline => {
                    1 + (now.duration_since(note.deadline).as_nanos() / note.interval.as_nanos())
                        as i64
                }

                READ | WRITE => {
                    let revents = ready.get(&key).copied().unwrap_or(0);

                    if revents == 0 {
                        continue;
                    }

                    if revents & libc::POLLNVAL != 0 {
                        return Err(libc::EBADF);
                    }

                    if let Some(edge) = &note.edge {
                        let mut event = libc::epoll_event { events: 0, u64: 0 };
                        let result =
                            unsafe { libc::epoll_wait(edge.as_raw_fd(), &mut event, 1, 0) };

                        if result < 0 {
                            return Err(error());
                        }

                        if result == 0 {
                            continue;
                        }

                        if event.events as i32 & (libc::EPOLLHUP | libc::EPOLLERR) != 0 {
                            flags |= 0x8000
                        }
                    }

                    if revents & (libc::POLLHUP | libc::POLLERR) != 0 {
                        flags |= 0x8000
                    }

                    let mut available = 0i32;

                    if key.1 == READ
                        && unsafe { libc::ioctl(key.0 as i32, libc::FIONREAD, &mut available) } < 0
                    {
                        return Err(error());
                    }

                    available as i64
                }

                _ => continue,
            };

            output(
                events.wrapping_add(written as u64 * size as u64),
                size,
                note.bytes,
                flags,
                data,
            )?;
            if key.1 == TIMER {
                let elapsed =
                    now.duration_since(note.deadline).as_nanos() % note.interval.as_nanos();
                note.deadline = now + (note.interval - Duration::from_nanos(elapsed as u64));
            }

            if key.1 == USER && flags & CLEAR != 0 {
                note.pending = false
            }

            if flags & DISPATCH != 0 {
                note.enabled = false
            }

            if flags & ONESHOT != 0 {
                queue.notes.remove(&key);
            }

            queue.cursor = Some(key);
            written += 1;

            if written == capacity {
                break;
            }
        }

        if written > 0 || limit.is_some_and(|end| now >= end) {
            return errno::from_linux(written as u64);
        }
    }
}
