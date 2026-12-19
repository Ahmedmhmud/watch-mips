# Test 02: Logical Instructions

> Verify that the simulator correctly performs bitwise logical operations between register values and immediate values.

## Instructions Covered

- `and`
- `or`
- `nor`
- `xor`
- `andi`
- `ori`

---

## Test Cases

### Test 1: AND Instruction

**Description:** Verify that `and` performs a bitwise AND operation between two source registers.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `12` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
and $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `8` |
| `$t1`    |           `12` |
| `$t2`    |           `10` |

<details>
<summary>Execution Screenshot</summary>

![AND Instruction](./../../assets/test-02-and.png)

</details>

---

### Test 2: OR Instruction

**Description:** Verify that `or` performs a bitwise OR operation between two source registers.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `12` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
or $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |           `14` |
| `$t1`    |           `12` |
| `$t2`    |           `10` |

<details>
<summary>Execution Screenshot</summary>

![OR Instruction](./../../assets/test-02-or.png)

</details>

---

### Test 3: NOR Instruction

**Description:** Verify that `nor` performs a bitwise NOR operation between two source registers.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |   `0` |
| `$t2`    |   `0` |

**Test Instruction:**

```asm
nor $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |   `0xFFFFFFFF` |
| `$t1`    |            `0` |
| `$t2`    |            `0` |

---

### Test 4: XOR Instruction

**Description:** Verify that `xor` performs a bitwise XOR operation between two source registers.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `12` |
| `$t2`    |  `10` |

**Test Instruction:**

```asm
xor $t0, $t1, $t2
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `6` |
| `$t1`    |           `12` |
| `$t2`    |           `10` |

<details>
<summary>Execution Screenshot</summary>

![XOR Instruction](./../../assets/test-02-xor.png)

</details>

---

### Test 5: ANDI Instruction

**Description:** Verify that `andi` performs a bitwise AND operation between a source register and an immediate value.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `12` |

**Test Instruction:**

```asm
andi $t0, $t1, 10
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |            `8` |
| `$t1`    |           `12` |

---

### Test 6: ORI Instruction

**Description:** Verify that `ori` performs a bitwise OR operation between a source register and an immediate value.

**Initial Values:**

| Register | Value |
| -------- | ----: |
| `$t1`    |  `12` |

**Test Instruction:**

```asm
ori $t0, $t1, 10
```

**Expected Result:**

| Register | Expected Value |
| -------- | -------------: |
| `$t0`    |           `14` |
| `$t1`    |           `12` |

---

> Successful execution confirms that logical instructions perform the expected bitwise operations and produce the correct results.
