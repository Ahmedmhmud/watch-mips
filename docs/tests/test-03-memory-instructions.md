# Test 03: Memory Instructions

> Verify that the simulator correctly performs memory write and read operations using the supported MIPS memory instructions.

## Instructions Covered

- `lw`
- `sw`

---

## Test Cases

### Test 1: SW Instruction

**Description:** Verify that `sw` stores the value of a source register into the specified memory address.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t0`    | `100` |
| `$t1`    |  `42` |

**Test Instruction:**

```asm
sw $t1, 0($t0)
```

**Expected Result:**

- Memory location at address `100` contains `42`.
- `$t0` remains `100`.
- `$t1` remains `42`.

<details>
<summary>Execution Screenshot</summary>

![SW Instruction](./../../assets/test-03-sw.png)

</details>

---

### Test 2: LW Instruction

**Description:** Verify that `lw` loads a value from the specified memory address into the destination register.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t0`    | `100` |

**Initial Memory:**

| Address | Value |
| ------: | ----: |
|   `100` |  `42` |

**Test Instruction:**

```asm
lw $t2, 0($t0)
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |          `100` |
| `$t2`    |           `42` |

<details>
<summary>Execution Screenshot</summary>

![LW Instruction](./../../assets/test-03-lw.png)

</details>

---

### Test 3: SW Instruction with Offset

**Description:** Verify that `sw` correctly calculates the memory address using a non-zero offset.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t0`    | `100` |
| `$t1`    |  `55` |

**Test Instruction:**

```asm
sw $t1, 4($t0)
```

**Expected Result:**

- Memory location at address `104` contains `55`.
- `$t0` remains `100`.
- `$t1` remains `55`.

---

### Test 4: LW Instruction with Offset

**Description:** Verify that `lw` correctly calculates the memory address using a non-zero offset and loads the stored value into the destination register.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t0`    | `100` |

**Initial Memory:**

| Address | Value |
| ------: | ----: |
|   `104` |  `55` |

**Test Instruction:**

```asm
lw $t2, 4($t0)
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |          `100` |
| `$t2`    |           `55` |

---

> Successful execution confirms that memory instructions correctly store and retrieve data while preserving memory consistency.
