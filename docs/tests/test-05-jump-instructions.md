# Test 05: Jump Instructions

> Verify that the simulator correctly executes jump instructions and updates the Program Counter (`PC`) to the specified target address.

## Instructions Covered

- `j`

---

## Test Cases

### Test 1: Unconditional Jump

**Description:** Verify that `j` transfers execution to the specified target address.

**Test Instruction:**

```asm id="9nh5wo"
j 16
```

**Expected Result:**

- The `PC` is updated to the specified jump target (`16`).
- Execution is transferred to the target address.

<details>
<summary>Execution Screenshot</summary>

![JUMP Instruction](./../../assets/test-05-jump.png)

</details>

---

> Successful execution confirms that jump instructions correctly transfer execution to the specified target address.
