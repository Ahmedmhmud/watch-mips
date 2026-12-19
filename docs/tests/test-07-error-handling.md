# Test 07: Error Handling

> Verify that the simulator correctly detects invalid inputs, handles execution errors, and provides clear feedback without unexpected behavior.

---

## Test Cases

### Test Case 1: Empty Input

**Input:**

```asm

```

**Expected Result:**

- Display `Write an instruction first.`
- Do not execute any instruction.
- Keep the simulator state unchanged.

### Test Case 2: Invalid Instruction

**Input:**

```asm
invalid $t0, $t1, $t2
```

**Expected Result:**

- Detect the unknown instruction mnemonic.
- Display an appropriate parsing error.
- Prevent instruction execution.

### Test Case 3: Invalid Operand

**Input:**

```asm
add $t0, $t1
```

**Expected Result:**

- Detect the incorrect number of operands.
- Display an appropriate parsing error.
- Prevent instruction execution.

### Test Case 4: Execution Error

**Input:**

```asm
lw $t0, 32767($zero)
```

**Expected Result:**

- Handle the execution failure if the memory access is invalid.
- Display an appropriate error message.
- Prevent the application from crashing.

### Test Case 5: Invalid Console Input

**Instruction:**

```asm
syscall
```

**Precondition:** Configure `$v0` to request integer input.

**Input:**

```text
hello
```

**Expected Result:**

- Reject the non-numeric input.
- Display an appropriate error message.
- Keep the console input available for another attempt.

---

> Successful execution of these tests confirms that the simulator handles common invalid inputs and execution errors while providing clear feedback to the user.
