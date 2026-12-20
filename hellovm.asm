# ---- A: Horner's method for 3x^2 + 2x + 1 at x = 5 ----
PUSH 3        # 0
PUSH 5        # 1
MUL           # 2
PUSH 2        # 3
ADD           # 4
PUSH 5        # 5
MUL           # 6
PUSH 1        # 7
ADD           # 8
PRINT         # 9

# ---- B: several values waiting on the stack ----
PUSH 100      # 10
PUSH 20       # 11
PUSH 3        # 12
MUL           # 13   stack: 100, 60
SUB           # 14   100 - 60
PRINT         # 15
PUSH 7        # 16
PUSH 7        # 17
MUL           # 18
PUSH 7        # 19
MUL           # 20   7 cubed
PRINT         # 21

# ---- C: negatives, truncating division, forward jumps ----
JUMP 25       # 22   skip the decoy
PUSH 999      # 23
PRINT         # 24
PUSH 0        # 25
PUSH 7        # 26
SUB           # 27   0 - 7
PUSH 2        # 28
DIV           # 29   -7 / 2
PRINT         # 30
JUMP 34       # 31   skip another decoy
PUSH 888      # 32
PRINT         # 33

# ---- D: POP discards the top of the stack ----
PUSH 1        # 34
PUSH 2        # 35
PUSH 3        # 36
POP           # 37   stack: 1, 2
ADD           # 38
PRINT         # 39

# ---- E: a big product that still fits in i32 ----
PUSH 46340    # 40
PUSH 46340    # 41
MUL           # 42
PRINT         # 43

# ---- F: jump to the end of the program (a clean halt) ----
JUMP 47       # 44
PUSH 777      # 45
PRINT         # 46
