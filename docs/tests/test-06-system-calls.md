# Test 06: System Calls

> Verify that the simulator correctly handles supported system calls, including integer and character input, console output, program termination, and unsupported system call codes.

## Instructions Covered

- `syscall`

---

## Test Cases

### Test 1: Print Integer

**Description:** Verify that the simulator reads an integer from `$a0` and produces the expected console output.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |   `1` |
| `$a0`    |  `42` |

**Test Instruction:**

```asm
syscall
```

**Expected Result:**

- The output is `42`.

<details>
<summary>Execution Screenshot</summary>

![SYSCALL Instruction](./../../assets/test-06-print-int.png)

</details>

---

### Test 2: Read Integer

**Description:** Verify that the simulator requests an integer from the user and stores the entered value in `$v0`.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |   `2` |

**Test Instruction:**

```asm
syscall
```

**User Input:**

```text
123
```

**Expected Result:**

- The simulator requests integer input.
- The entered value is stored in `$v0`.

| Register | Expected Value |
| -------- | -------------: |
| `$v0`    |          `123` |

<details>
<summary>Execution Screenshot</summary>

![SYSCALL-2 Instruction](./../../assets/test-06-read-int.png)

</details>

---

### Test 3: Print Character

**Description:** Verify that the simulator reads an ASCII value from `$a0` and produces the corresponding character as console output.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |  `11` |
| `$a0`    |  `65` |

**Test Instruction:**

```asm
syscall
```

**Expected Result:**

- The output is the character `A`.

<details>
<summary>Execution Screenshot</summary>

![SYSCALL-3 Instruction](./../../assets/test-06-print-char.png)

</details>

---

### Test 4: Read Character

**Description:** Verify that the simulator requests a character from the user and stores its ASCII value in `$v0`.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |  `12` |

**Test Instruction:**

```asm
syscall
```

**User Input:**

```text
A
```

**Expected Result:**

- The simulator requests character input.
- The ASCII value of the entered character is stored in `$v0`.

| Register | Expected Value |
| -------- | -------------: |
| `$v0`    |           `65` |

---

### Test 5: Exit

**Description:** Verify that the simulator resets its state when the exit system call is invoked.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |  `10` |

**Test Instruction:**

```asm
syscall
```

**Expected Result:**

- The simulator executes the exit system call.
- The simulator state is reset using `clear()`.
- The registers and other CPU state return to their initial values.

---

### Test 6: Unsupported System Call

**Description:** Verify that the simulator rejects unsupported system call codes.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$v0`    |  `99` |

**Test Instruction:**

```asm
syscall
```

**Expected Result:**

- The simulator returns an `UnsupportedCode` error.
- The error message is:

```text
Unsupported syscall code: 99
```

---

> Successful execution confirms that supported system calls correctly handle their requested operations and produce the expected behavior.
