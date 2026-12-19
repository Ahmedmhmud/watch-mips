# Test 01: Arithmetic Instructions

> Verify that the simulator correctly executes arithmetic instructions and stores the expected results in the destination registers.

## Instructions Covered

- `add`
- `sub`
- `addi`
- `slt`
- `slti`

---

## Test Cases

### Test 1: ADD Instruction

**Description:** Verify that `add` correctly adds the values of two source registers.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `10` |
| `$t2`    |   `5` |

**Test Instruction:**

```asm
add $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |           `15` |
| `$t1`    |           `10` |
| `$t2`    |            `5` |

<details>
<summary>Execution Screenshot</summary>

![ADD Instruction](./../../assets/test-01-add.png)

</details>

---

### Test 2: SUB Instruction

**Description:** Verify that `sub` correctly subtracts the value of the second source register from the first.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `10` |
| `$t2`    |   `5` |

**Test Instruction:**

```asm
sub $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `5` |
| `$t1`    |           `10` |
| `$t2`    |            `5` |

<details>
<summary>Execution Screenshot</summary>

![SUB Instruction](./../../assets/test-01-sub.png)

</details>

---

### Test 3: ADDI Instruction

**Description:** Verify that `addi` adds an immediate value to a source register and stores the result in the destination register.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `10` |

**Test Instruction:**

```asm
addi $t0, $t1, 5
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |           `15` |
| `$t1`    |           `10` |

<details>
<summary>Execution Screenshot</summary>

![ADDI Instruction](./../../assets/test-01-addi.png)

</details>

---

### Test 4: SLT Instruction

**Description:** Verify that `slt` performs a signed comparison between two registers, setting the destination register to `1` if the first value is less than the second, or `0` otherwise.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
slt $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `1` |
| `$t1`    |            `5` |
| `$t2`    |           `10` |

<details>
<summary>Execution Screenshot</summary>

![SLT Instruction](./../../assets/test-01-slt.png)

</details>

---

### Test 5: SLT Instruction — False Condition

**Description:** Verify that `slt` sets the destination register to `0` when the first value is greater than the second.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `10` |
| `$t2`    |   `5` |

**Test Instruction:**

```asm
slt $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `0` |
| `$t1`    |           `10` |
| `$t2`    |            `5` |

---

### Test 6: SLTI Instruction

**Description:** Verify that `slti` sets the destination register to `1` when the source register value is less than the immediate value.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |

**Test Instruction:**

```asm
slti $t0, $t1, 10
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `1` |
| `$t1`    |            `5` |

<details>
<summary>Execution Screenshot</summary>

![SLTI Instruction](./../../assets/test-01-slti.png)

</details>

---

### Test 7: SLTI Instruction — False Condition

**Description:** Verify that `slti` sets the destination register to `0` when the source register value is greater than the immediate value.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `5` |

**Test Instruction:**

```asm
slti $t0, $t1, 3
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `0` |
| `$t1`    |            `5` |

---

> Successful execution confirms that arithmetic instructions produce the expected results across different operand values.
