# Test 04: Branch Instructions

> Verify that the simulator correctly evaluates branch conditions and updates the Program Counter (`PC`) according to the comparison result.

## Instructions Covered

- `beq`
- `bne`

---

## Test Cases

### Test 1: BEQ — Branch Taken

**Description:** Verify that `beq` branches when the two source registers contain equal values.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |
| `$t2`    |   `5` |

**Test Instruction:**

```asm
beq $t1, $t2, 4
```

**Expected Result:**

- The branch condition is satisfied because `$t1 == $t2`.
- The `PC` is updated to the branch target.

<details>
<summary>Execution Screenshot</summary>

![BEQ Instruction](./../../assets/test-04-beq.png)

</details>

---

### Test 2: BEQ — Branch Not Taken

**Description:** Verify that `beq` does not branch when the two source registers contain different values.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
beq $t1, $t2, 1
```

**Expected Result:**

- The branch condition is not satisfied because `$t1 != $t2`.
- The `PC` advances to the next sequential instruction.

---

### Test 3: BNE — Branch Taken

**Description:** Verify that `bne` branches when the two source registers contain different values.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
bne $t1, $t2, 1
```

**Expected Result:**

- The branch condition is satisfied because `$t1 != $t2`.
- The `PC` is updated to the branch target.

---

### Test 4: BNE — Branch Not Taken

**Description:** Verify that `bne` does not branch when the two source registers contain equal values.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |
| `$t2`    |   `5` |

**Test Instruction:**

```asm
bne $t1, $t2, 1
```

**Expected Result:**

- The branch condition is not satisfied because `$t1 == $t2`.
- The `PC` advances to the next sequential instruction.

---

> Successful execution confirms that branch instructions correctly evaluate conditions and update the program counter when required.
