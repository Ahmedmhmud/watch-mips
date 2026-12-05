# Register File — عقد التكامل بين الـ Simulator والـ UI

الملف المسؤول في الفرونت: `app/src/register-file.ts`

---

## ملخص سريع

- ابعت **الـ 32 قيمة كلها** كل مرة، مش اللي اتغير بس.
- الفرونت هو اللي بيقارن بالقيم القديمة ويعمل highlight للـ registers اللي اتغيرت.
- `$zero` (register 0) **ثابت في الواجهة على 0**، لكن لازم تبعت مكانه في الـ array (32 عنصر).
- القيم 32-bit. الأبسط تبعتهم كـ `u32` من `0` لـ `4294967295`.
- الـ array لازم تكون **بالترتيب**: `index = رقم الـ register` من 0 لـ 31.
- نادي `render` مرة بعد التحميل، ومرة بعد كل `step`.

---

## الـ API المتاح في الفرونت

```ts
// يستبدل الحالة كلها. لازم 32 قيمة بالظبط.
registerFile.render({ registers: number[] }): void

// يحدّث register واحد.
registerFile.setRegister(index: number, value: number): void

// يرجّع كل القيم لصفر.
registerFile.reset(): void

// يقرأ قيمة register (unsigned 32-bit).
registerFile.getRegister(index: number): number
```

---

## إجابات مباشرة

### 1) أبعت القيم كلها ولا اللي اتغير بس؟

**ابعت الـ 32 كلها.** ده الأبسط والأأمن، والفرونت already بيعمل الـ diff بنفسه:

```ts
render(state) {
  for (let i = 0; i < 32; i++) {
    const changed = state.registers[i] !== previous[i];
    // يعمل flash لو changed
  }
}
```

فمش محتاج تحسب delta ولا تعمل tracking في الـ Rust.

> ملاحظة: أول `render` بعد فتح الصفحة مش بيعمل flash لأي register (لأن دي أول مرة بتتعرض القيم). الـ flash يبدأ من التحديث اللي بعده.

لو حابب تبعت delta برضه ينفع، بس مش مستحسن:

```ts
const changed = await invoke<Record<string, number>>("step");
for (const [index, value] of Object.entries(changed)) {
  registerFile.setRegister(Number(index), value);
}
```

عيوب الـ delta:
- لازم تتأكد إن الـ indices أرقام (الـ JSON بيرجّع المفاتيح strings).
- لو register اتغير ورجع لنفس قيمته في نفس الـ step، الـ UI مش هيعرف.
- أصعب في الـ debugging.

### 2) الـ `$zero` ثابت ولا بيتبعت مع القيم؟

**الاتنين: ثابت في الواجهة، ومطلوب تبعت مكانه.**

- الفرونت بيفرض `register[0] = 0` مهما كانت القيمة اللي جاية.
- لكن `render` بيرفض أي array طولها مش 32، فـ index 0 لازم يكون موجود في الـ array.
- ابعت `0` في أول عنصر وخلاص.

```json
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, ...]   // 32 عنصر
```

### 3) القيم signed ولا unsigned؟

ابعتهم **`u32`** (0 .. 4294967295). الواجهة بتعرض:

- الـ hex كـ `0xFFFFFFFF`
- والـ decimal كـ **signed** تحته (`-1`)

فلو بعت `4294967295` هيظهر `0xFFFFFFFF` و `-1`. ولو بعت `-1` كـ number، نفس النتيجة (بيتحول لـ `>>> 0`). الأفضل `u32` من ناحية الـ Rust.

> ممنوع تبعت `NaN` أو `Infinity` أو strings.

### 4) إمتى أنادي `render`؟

| اللحظة | الإجراء |
|---|---|
| التطبيق فتح / بعد `load` | `render` بالحالة الابتدائية |
| بعد كل `step` / `clock` | `render` بالحالة الجديدة |
| بعد `reset` | `render` أو `registerFile.reset()` |
| بعد تحميل برنامج جديد | `render` بالحالة بعد التحميل |

مش لازم تناديها في كل frame — مرة لكل خطوة simulation كفاية.

---

## شكل الـ Tauri command المقترح (Rust)

```rust
#[derive(Clone, serde::Serialize)]
pub struct RegisterFile {
    pub regs: [u32; 32],
}

impl RegisterFile {
    pub fn snapshot(&self) -> [u32; 32] {
        self.regs
    }
}

#[tauri::command]
fn get_register_file(state: tauri::State<'_, AppState>) -> [u32; 32] {
    state.sim.lock().unwrap().registers.snapshot()
}
```

تسجيله في `lib.rs`:

```rust
.invoke_handler(tauri::generate_handler![get_register_file])
```

`[u32; 32]` بيتسيريالايز كـ JSON array عادي:

```json
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

---

## الاستخدام في الفرونت

```ts
import { invoke } from "@tauri-apps/api/core";

const registers = await invoke<number[]>("get_register_file");

if (registers.length !== 32) {
  throw new Error(`Expected 32 registers, got ${registers.length}`);
}

registerFile.render({ registers });
```

لو الـ command بيرجّع object:

```ts
const state = await invoke<{ registers: number[] }>("get_register_file");
registerFile.render(state);
```

---

## خريطة الـ registers

| # | الاسم | # | الاسم | # | الاسم | # | الاسم |
|---|---|---|---|---|---|---|---|
| 0 | `$zero` | 8 | `$t0` | 16 | `$s0` | 24 | `$t8` |
| 1 | `$at` | 9 | `$t1` | 17 | `$s1` | 25 | `$t9` |
| 2 | `$v0` | 10 | `$t2` | 18 | `$s2` | 26 | `$k0` |
| 3 | `$v1` | 11 | `$t3` | 19 | `$s3` | 27 | `$k1` |
| 4 | `$a0` | 12 | `$t4` | 20 | `$s4` | 28 | `$gp` |
| 5 | `$a1` | 13 | `$t5` | 21 | `$s5` | 29 | `$sp` |
| 6 | `$a2` | 14 | `$t6` | 22 | `$s6` | 30 | `$fp` |
| 7 | `$a3` | 15 | `$t7` | 23 | `$s7` | 31 | `$ra` |

---

## الأخطاء والسلوك عند input غلط

| الحالة | السلوك |
|---|---|
| `registers.length !== 32` | `render` يرمي `Error` والواجهة تفضل زي ما هي |
| `index` مش integer أو بره 0..31 | `setRegister` يرمي `RangeError` |
| قيمة `NaN` / `Infinity` | تتحول لـ `0` بصمت — متبعتهاش |
| قيمة string بدل number | TypeScript هيمنعها في الفرونت؛ في الـ JSON حوّلها لـ number |
| `register[0]` بأي قيمة | بتتجاهل وبتتعرض `0` |

---

## سيناريو كامل

```
1. التطبيق يفتح
   → invoke("get_register_file")  →  [32 zeros]
   → registerFile.render({ registers })

2. المستخدم يضغط Step
   → invoke("step")               →  الحالة الجديدة (32 قيمة)
   → registerFile.render({ registers: newState })
   → الـ registers اللي اتغيرت تعمل flash

3. المستخدم يضغط Reset
   → invoke("reset")
   → registerFile.render({ registers: [0,0,...] })
```

---

## للتجربة السريعة أثناء التطوير (بدون باك)

افتح الـ Console في المتصفح:

```js
registerFile.setRegister(8, 0xDEADBEEF)
registerFile.getRegister(8)   // 3735928559
registerFile.reset()
```

`registerFile` متاح على `window` من `main.ts`.
