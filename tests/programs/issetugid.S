.include "check.inc"

    # issetugid()
    call_sys 253
    expect 0

    jmp success
