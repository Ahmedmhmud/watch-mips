# Watch-MIPS — دليل التسليم الشامل (الفرونت)

آخر تحديث: 5 ديسمبر 2026 — الفرع `front.1`

الملف ده هو المرجع الوحيد لأي حد هيشتغل على الفرونت بعد كده: إيه اللي موجود،
كل ملف بيعمل إيه وليه اتعمل بالشكل ده، وإزاي توصّل شغلك من غير ما تكسر شغل
حد تاني.

---

## 0) إحنا واقفين فين؟

### اللي خلص

| الجزء | الحالة |
|---|---|
| شبكة الـ 32 register | ✅ شغالة، مع highlight لأي قيمة بتتغير |
| محرر التعليمات (Input) | ✅ أرقام سطور + تلوين MIPS + تعليقات |
| أزرار Reset / Execute | ✅ موجودة، Execute لسه بيبعت event ومش موصول بالتنفيذ |
| التحقق `parse` | ✅ موصول عبر `app/src/data/simulator.ts` (جوه Tauri) |
| شريط إشارات الـ Control | ✅ موجود تحت الـ registers (قيم ثابتة لحد الآن) |
| التابات (Registers / Datapath) | ✅ شغالة بالـ hash والكيبورد |
| التصميم المتجاوب | ✅ 8 / 4 / 2 أعمدة حسب عرض الشاشة |
| التوثيق | ✅ 3 ملفات في `docs/` |

### اللي لسه

| الجزء | مين مسؤول عنه |
|---|---|
| تاب الـ Datapath (الرسمة) | فريق الـ Datapath (فرونت) — المكان والتاب جاهزين، يبدأ من `app/src/views/datapath.ts` |
| توصيل `execute` / `reset` وعرض النتائج | فريق الـ Data Fetch (باك + ربط) |
| حالة مشتركة بين الـ panels | اللي هيبدأ الـ Datapath (مقترح جاهز تحت) |
| عمل commit | صاحب الشغل الحالي — كل حاجة لسه uncommitted |

---

## 1) إزاي تشغّل المشروع

```powershell
cd E:\watchmips.main\watch-mips\app
npm install            # أول مرة بس
npm run tauri dev      # يفتح نافذة التطبيق (ويشغّل Vite تحتها)
```

- **شغّل من نافذة Tauri، مش من المتصفح.** الـ `parse` و`invoke` بيشتغلوا جوه Tauri بس.
- **مش تفتح `index.html` بالدبل كليك.** المتصفح مش بيفهم TypeScript، والمسارات
  اللي بتبدأ بـ `/` بتتحول لجذر الـ drive. لازم Vite هو اللي يخدم الملفات.
- فحص الأنواع: `.\node_modules\.bin\tsc.cmd --noEmit` (لازم يطلع `TYPECHECK OK`).
- البناء: `npm run build`.

### مشاكل تشغيل معروفة

| المشكلة | الحل |
|---|---|
| `npm` مرفوض بسبب Execution Policy | استخدم `npm.cmd` أو `& ".\node_modules\.bin\tsc.cmd"` |
| البورت 1420 مشغول | Vite متظبط `strictPort: true`، يعني هيفشل بدل ما يغيّر البورت — اقفل العملية القديمة |
| الصفحة فاضية بعد reload | الـ dev server واقف — شغّل `npm run dev` تاني |
| `invoke` بيرمي error | الـ command مش مسجّلة في `generate_handler!` أو الـ backend وقع — الرسالة بتظهر في `#program-status` |

---

## 2) خريطة الملفات

```
app/
├─ index.html                  ← هيكل الصفحة (HTML فقط)
├─ src/
│  ├─ main.ts                  ← نقطة التشغيل وربط كل حاجة
│  ├─ register-file.ts         ← مكوّن الـ 32 register + الـ API
│  ├─ code-editor.ts           ← محرر التعليمات (تلوين + أرقام سطور)
│  ├─ data/
│  │  └─ simulator.ts          ← كل نداءات Tauri (`parse` حاليًا)
│  ├─ layout/
│  │  └─ tabs.ts               ← متحكم التابات (عام ومستقل)
│  ├─ views/
│  │  └─ datapath.ts           ← مكان شغل فريق الـ Datapath (جاهز ومتوصّل)
│  └─ styles.css               ← كل الألوان والستايل
└─ src-tauri/                  ← جانب Rust (مش جزء من شغل الفرونت)
   └─ src/lib.rs               ← حاليًا فيه `greet` بس
docs/
├─ register-file-api.md        ← عقد بيانات الـ registers مع الباك
├─ frontend-structure.md       ← شرح الهيكل وقواعد التابات
└─ handoff.md                  ← الملف ده
```

---

## 3) شرح كل ملف — إيه هو، ليه، وإزاي بيشتغل

### 3.1 `app/index.html`

**وظيفته:** الهيكل الثابت للصفحة. مفيش أي منطق هنا — كل الـ registers بتتبني
من TypeScript.

**الشكل العام:**

```
<main class="app">
  <header class="header">
     العنوان + شريط التابات
  </header>

  <div class="views">
     <section id="view-registers">   ← التاب الأساسي
        <div class="workspace">
           <div class="workspace__top">
              <section class="program-panel"> ... </section>   ← شمال
              <section class="register-file"> ... </section>   ← يمين
           </div>
           <section class="control-bar"> ... </section>        ← تحت
        </div>
     </section>

     <section id="view-datapath">    ← مكان فريق الـ Datapath
        <div class="panel-placeholder"> ... </div>
     </section>
  </div>
</main>
```

**نقطة مهمة — التابات مش أزرار عادية.** كل زرار مكتوب عليه:

```html
<button role="tab" data-view="registers" aria-controls="view-registers">
```

وكل panel:

```html
<section role="tabpanel" id="view-registers" aria-labelledby="tab-registers">
```

`tabs.ts` بيلقط أي عنصر فيه `role="tab"` أو `role="tabpanel"` أوتوماتيك.
فلو عايز تضيف تاب جديد، **مش محتاج تلمس TypeScript** — زر + section وبس.

**محرر التعليمات** جوه `.program-panel`:

```html
<div class="code-editor">
  <pre class="code-editor__gutter" aria-hidden="true"></pre>
  <div class="code-editor__surface">
    <pre class="code-editor__highlight" aria-hidden="true"><code></code></pre>
    <textarea id="program-input" class="code-editor__input" wrap="off"></textarea>
  </div>
</div>
```

- الـ `<pre class="code-editor__gutter">` هو عمود الأرقام (1، 2، 3...).
- الـ `<pre class="code-editor__highlight">` هو النص الملون.
- الـ `<textarea>` هو اللي المستخدم بيكتب فيه فعليًا، لكن **نصه شفاف** — إحنا
  شايفين الطبقة الملونة اللي تحته.

**شريط الـ Control** تحت خالص. كل إشارة ليها `data-signal`:

```html
<li class="signal">
  <span class="signal__name">RegWrite</span>
  <span class="signal__value" data-signal="regWrite">0</span>
</li>
```

الأسماء المتاحة:

```
regDst  branch  memRead  memToReg  aluOp  memWrite  aluSrc  regWrite  zero
```

> `zero` مش من الـ Control Unit — هو خارج من الـ ALU. حطيناه في نفس الشريط
> لأنه جزء من الصورة اللي بتتفرج عليها، لكنه مش إشارة تحكم.

**ليه الـ ids لسه `program-*`؟** لأن الاسم ممكن يرجع "Program" لو المشروع
اتوسّع لأكتر من تعليمة. تغيير الـ label لوحده كفاية، والكود مش هيتأثر.

---

### 3.2 `app/src/main.ts`

**وظيفته:** نقطة التشغيل. بيربط الـ HTML بالمكوّنات. مفيش أي منطق محاكاة هنا
— ده مكان الربط بالباك لاحقًا.

**ترتيب الشغل:**

1. `setupTabs(document)` — يشغّل التابات.
2. يلاقي `#registerFile`، ولو مش موجود يرمي Error واضح.
3. `createRegisterFile(container)` — يبني 32 خلية.
4. `render` بقيم صفر — عشان أول مرة مفيش flash.
5. `window.registerFile = registerFile` — للتجربة من الكونسول.
6. `setupCodeEditor(#program-input)` — يشغّل التلوين وأرقام السطور.
7. يربط أزرار Reset و Execute.

**زرار Reset:**

```ts
registerFile.reset();
setStatus("Registers reset to 0.");
```

> ملاحظة: `reset()` جواه بينادي `render` بقيم صفر. وبما إن الواجهة اتعرضت قبل
> كده، أي register كان فيه قيمة هيعمل flash وهو راجع لصفر. ده مقصود.

**زرار Execute (السلوك الحالي):**

```ts
const program = programInput?.value.trim() ?? "";

if (program === "") {
  setStatus("Write an instruction first.");
  return;
}

window.dispatchEvent(new CustomEvent("app:execute", { detail: { program } }));
setStatus("Execute requested — simulator is not connected yet.");
```

**ليه بنبعت event بدل ما ننادي الباك مباشرة؟** عشان نفصل الواجهة عن الداتا:

- النهارده مفيش باك موصول، فالزرار لسه بيعمل حاجة مفيدة (بيبعت الحدث).
- بكرة، فريق الـ Data Fetch يقدر يسمع للحدث ده ويستبدله بـ `invoke` من غير
  ما يلمس الـ HTML.
- لو حبوا يلغوا الحدث ويستدعوا `invoke` جوه `main.ts` مباشرة، برضه ينفع —
  مفيش حاجة تانية متعودة عليه غير المستمع اللي هما هيكتبوه.

**`setStatus`:**

```ts
function setStatus(message: string): void {
  programStatus.classList.remove("is-error");
  programStatus.textContent = message;
}
```

بيشيل كلاس الخطأ أول ما تكتب رسالة عادية. لو عايز تعرض خطأ:

```ts
programStatus.classList.add("is-error");
programStatus.textContent = error;
```

**الـ `window.registerFile`:** متاح عشان تجرب بسرعة من كونسول المتصفح:

```js
registerFile.setRegister(8, 0xdeadbeef)
registerFile.getRegister(8)   // 3735928559
registerFile.reset()
```

---

### 3.3 `app/src/register-file.ts`

**وظيفته:** عرض الـ 32 register بس. **مش عارف** القيم جاية منين — أي طبقة
داتا بتنادي `render` أو `setRegister` وهو بيعرض.

**البناء مرة واحدة:** `createRegisterFile` بيعمل 32 خلية DOM مرة واحدة عند
التحميل، وبيحتفظ بمرجع لكل خلية (`hex` و `decimal`) في مصفوفة. بعد كده أي
تحديث بيغيّر `textContent` بس — مفيش إعادة بناء للـ DOM، فالأداء ثابت ومفيش
فقدان للـ animation.

**شكل الخلية:**

```
┌─────────────────┐
│ 8        $t0    │  ← الرقم والاسم
│ 0x00000000      │  ← hex
│ 0               │  ← signed decimal
└─────────────────┘
```

**الـ API:**

| الدالة | بتعمل إيه | الأخطاء |
|---|---|---|
| `render({ registers })` | تستبدل الحالة كلها (لازم 32 قيمة) | `Error` لو الطول ≠ 32 |
| `setRegister(index, value)` | تحدّث register واحد | `RangeError` لو index مش integer أو بره 0..31 |
| `getRegister(index)` | ترجّع القيمة unsigned | استخدمها في المدى 0..31 |
| `reset()` | كل القيم صفر | — |

**الـ diff والـ flash:**

- أول `render` بعد التحميل **مابيعملش flash** لأي خلية (دي أول مرة بتتعرض
  القيم، ومفيش "تغيير" حقيقي).
- من التحديث التاني، أي قيمة اتغيرت بتاخد كلاس `is-changed` والـ CSS بيشغّل
  أنيميشن 700ms.
- الأنيميشن بيتعاد تشغيله حتى لو نفس الخلية اتغيرت مرتين ورا بعض، عن طريق
  قراءة `offsetWidth` بينهم (إجبار المتصفح يعيد الـ reflow).

**`$zero` (index 0):**

- الواجهة بتفرضه `0` مهما كانت القيمة الجاية.
- لكن لازم يتبعت مكانه في الـ array (32 عنصر)، وإلا `render` هيرفض.
- الخلية بتاخد كلاس `is-zero` عشان تبان باهتة شوية.

**التنسيق:**

- `formatHex(0xDEADBEEF)` → `"0xDEADBEEF"` (8 خانات، حروف كبيرة).
- `formatSigned(0xFFFFFFFF)` → `"-1"`.
- القيم بتتخزن داخليًا كـ unsigned 32-bit (`>>> 0`).

**ليه الـ أسماء في ملف واحد؟** `REGISTER_NAMES` مصفوفة ثابتة بنفس ترتيب
`Register::index()` في `simulator/src/isa.rs`. يعني `registers[8]` في الباك =
`$t0` في الواجهة، من غير أي mapping.

---

### 3.4 `app/src/code-editor.ts`

**وظيفته:** يخلّي مربع الكتابة يبان كأنه VS Code: أرقام سطور على الشمال،
وتلوين للتعليمات والـ registers والتعليقات.

**ليه textarea + pre فوق بعض؟**

- الـ `contenteditable` كان هيبقى معقد: مؤشر، تحديد، undo/redo، IME،
  accessibility... كله لازم يتكتب يدويًا.
- الـ `textarea` بياخد كل ده من المتصفح **مجانًا**.
- فالحل: `<textarea>` نصه **شفاف** (`color: transparent`) وفوقه طبقة `<pre>`
  فيها نفس النص ملون. الـ caret بيظهر عادي (`caret-color`)، والكتابة بتبان
  من الطبقة اللي تحت.

**شرط أساسي:** الطبقتين لازم يكون ليهم **نفس**:
`font-family` / `font-size` / `line-height` / `padding` / `letter-spacing` /
`white-space`. أي اختلاف في واحد منهم هيخلي النص الملون يزحزح عن المؤشر.
كل القيم دي متظبطة في `.code-editor__highlight` و `.code-editor__input`.

**التلوين بيدعم:**

| النوع | مثال | اللون |
|---|---|---|
| تعليمة | `add`, `lw`, `beq` | `--color-code-op` |
| register | `$t0`, `$sp`, `$31` | `--color-code-reg` |
| رقم | `42`, `0x10` | `--color-code-num` |
| تعليق | `# anything` | `--color-code-comment` |
| label | `loop:` | `--color-code-label` |

- التعليق بيلغي أي تلوين بعده في نفس السطر (لأنه بياخد باقي السطر).
- كل النص بيتهرّب (`&`, `<`, `>`) قبل ما يتحط في HTML، فمفيش XSS من نص
  المستخدم.
- أي سطر فاضي بياخد ارتفاعه الطبيعي عشان أرقام السطور تفضل متطابقة.

**أرقام السطور:** بتتولد من عدد الأسطر في الـ textarea، وبتتزامن مع الـ
scroll الرأسي. المحرر `wrap="off"` فمفيش لفّ أسطر، والتمرير الأفقي متزامن كمان.

**`Tab`:** بيدخل مسافتين بدل ما ينقل الفوكس لبرة المحرر.

**لو حبيت تحط قيمة برمجيًا:**

```ts
input.value = "add $t0, $t1, $t2";
input.dispatchEvent(new Event("input")); // مهم: بيشغّل التلوين
```

**حدوده:** التلوين بصري بس — مش بيفهم اللغة. مفيش إكمال تلقائي ولا كشف
أخطاء. التحقق الحقيقي هو `parse` من الباك.

---

### 3.5 `app/src/layout/tabs.ts`

**وظيفته:** متحكم تابات عام. **مش عارف** حاجة عن الـ registers ولا الـ
datapath — بيشتغل على أي عناصر فيها `role="tab"` و `role="tabpanel"`.

**إزاي بيشتغل:**

1. بيلقط كل التابات والـ panels من الـ DOM.
2. `activate(view)`:
   - بيحدد `aria-selected="true"` للتاب المختار و`false` للباقي.
   - بيحدد `tabIndex` (المختار 0، الباقي -1) عشان الكيبورد يمشي صح.
   - بيخفي كل الـ panels ما عدا المختار (`panel.hidden = true`).
3. الـ hash هو مصدر الحقيقة: `#registers` / `#datapath`.
   - أي تغيير في الـ hash (حتى زرار Back) بيحدّث الشاشة.
   - فتح لينك فيه hash بيفتح نفس التاب.
4. الكيبورد: `ArrowLeft` / `ArrowRight` / `Home` / `End`.

**ليه بنخفي بدل ما نشيل من الـ DOM؟**

- لو شلنا الـ panel، هنفقد الـ state اللي جواه (قيم، scroll، مستمعين أحداث).
- الإخفاء بيحافظ على كل حاجة زي ما هي، والرجوع للتاب بيبقى فوري.
- ده مهم جدًا للـ Datapath: الرسمة مش هتتبني من الأول كل مرة.

**إضافة تاب جديد:** زر + section في `index.html` وبس. التفاصيل في
`docs/frontend-structure.md`.

---

### 3.6 `app/src/styles.css`

**وظيفته:** كل الستايل. أهم حاجة فيه إن **كل الألوان tokens** في `:root`،
فالفريق كله بيغيّر من مكان واحد.

**التوكنز:**

| المجموعة | أمثلة |
|---|---|
| الصفحة | `--color-bg`, `--color-text`, `--color-muted`, `--color-border`, `--color-accent` |
| الـ registers | `--color-panel`, `--color-cell`, `--color-flash`, `--color-on-accent` |
| الأخطاء | `--color-danger` |
| الكود | `--color-code-op`, `--color-code-reg`, `--color-code-num`, `--color-code-comment`, `--color-code-label` |
| الخط | `--font-mono` |

**`box-sizing: border-box` عام:** أي عنصر بـ `width: 100%` جوه grid مش
هيتعدى عموده. ده اللي حلّ مشكلة الـ textarea اللي كانت بتدخل تحت الـ
register file.

**اللّيوت:**

- `.app`: عمود flex بارتفاع الشاشة.
- `.header`: 72px على الأقل، العنوان شمال والتابات يمين.
- `.workspace__top`: grid بعمودين — البرنامج `minmax(220px, 280px)` والـ
  registers بياخدوا الباقي.
- `.register-grid`: 8 أعمدة × 4 صفوف، بيتعبأ صف صف (0-7، 8-15، ...).
- `.control-bar`: صف مرن بيلف لو المساحة ضاقت.

**الـ breakpoints:**

| العرض | السلوك |
|---|---|
| > 1100px | برنامج شمال + registers يمين |
| ≤ 1100px | البرنامج فوق والـ registers تحته |
| ≤ 900px | 4 أعمدة registers |
| ≤ 560px | عمودين registers + padding أصغر |

**قاعدة:** ممنوع تكتب hex جديد في أي component. لو محتاج لون، ضيف token في
`:root` واستخدمه.

---

### 3.7 ملفات `docs/`

| الملف | لمين |
|---|---|
| `register-file-api.md` | فريق الـ Data Fetch — عقد بيانات الـ registers بالتفصيل (u32، `$zero`، signed/unsigned، الأخطاء) |
| `frontend-structure.md` | أي حد هيضيف تاب أو panel — الهيكل + عقد `parse` + قواعد التابات |
| `handoff.md` | الملف ده — الصورة الكاملة |

---

## 4) تدفق البيانات الحالي

```
┌──────────────┐
│  textarea    │──input──► code-editor.ts (تلوين + أرقام سطور)
└──────────────┘
       │
       │ المستخدم يضغط Execute
       ▼
┌──────────────┐
│   main.ts    │
│ 1. trim      │
│ 2. فاضي؟ → رسالة
│ 3. dispatch  │──► window: "app:execute" { program }
└──────────────┘
       │
       │ (لسه مش موصول)
       ▼
   Tauri / Rust
       │
       │ المفروض يرجع 32 قيمة
       ▼
registerFile.render({ registers }) ──► تحديث الخلايا + flash
```

**اللي ناقص:** الجزء اللي بين الـ event والـ `render`. ده شغل الـ Data Fetch.

---

## 5) عقد بيانات الـ registers (مختصر)

التفاصيل الكاملة في `docs/register-file-api.md`، لكن الأساسيات:

- ابعت **الـ 32 قيمة كلها** كل مرة، مش اللي اتغير بس.
- الترتيب `0..31`، و`index = رقم الـ register` (نفس `Register::index()` في
  `isa.rs`).
- `$zero` لازم يكون موجود في الـ array (القيمة 0)، والواجهة بتفرضه 0.
- القيم `u32` (0 .. 4294967295). الواجهة بتعرض hex + signed decimal.
- أول `render` مابيعملش flash؛ اللي بعده بيعمل.
- `render` بيرمي `Error` لو الطول مش 32.

---

## 6) تعليمات فريق الـ **Datapath** (فرونت)

### نطاقك

`app/src/views/datapath.ts` بس. **ماتلمسش**:

- `register-file.ts`
- `code-editor.ts`
- `layout/tabs.ts`
- `main.ts` (التركيب جاهز — مش محتاج تلمسه)

### الوضع الحالي: المكان جاهز ومتوصّل

`app/src/views/datapath.ts` موجود بالفعل، و`main.ts` بينادي
`createDatapath(#view-datapath)` مرة واحدة عند التحميل:

```ts
const datapathView = document.querySelector<HTMLElement>("#view-datapath");
if (datapathView) {
  const datapath = createDatapath(datapathView);
  Object.assign(window, { datapath });
}
```

**التاب مش بيبعت أي حاجة للـ view.** هو بس بيغيّر `hidden` على
`#view-datapath`، والـ view بيحدّث نفسه من `update()` — سواء كان ظاهر أو مخفي.

الـ API الموجود:

```ts
export interface DatapathState {
  pc?: number;
  signals?: Record<string, string | number>;
}

export interface DatapathView {
  readonly element: HTMLElement;
  update(state: DatapathState): void;
}
```

### خطوات الشغل

1. افتح `app/src/views/datapath.ts`.
2. بدّل الـ markup الوهمي جوه `createDatapath` بالرسمة (SVG أو HTML/CSS).
3. املأ `update(state)`:
   - `state.pc` → رقم الـ PC في الرسمة.
   - `state.signals.regWrite` إلخ → كلاس `is-active` على الجزء/السلك الصح.
4. جرّب من كونسول المتصفح قبل ما الداتا تتوصل:

```js
datapath.update({ pc: 0x00400000, signals: { regWrite: 1, aluSrc: 0 } })
```

5. لما الـ Data Fetch يجهز، بينادي نفس الدالة بالـ snapshot:

```ts
datapath.update({
  pc: snapshot.next_pc,
  signals: snapshot.controlSignals,
  activeWires: snapshot.activeWires,
  activeComponents: snapshot.activeComponents,
});
```

### الشكل الحقيقي للـ Snapshot (من الباك)

`simulator/src/components/result.rs` عرّف `Snapshot` بالفعل:

| Rust (snake_case) | الاستخدام في الواجهة |
|---|---|
| `registers: [u32; 32]` | `registerFile.render({ registers })` |
| `next_pc` | `DatapathState.pc` |
| `control_signals` | `DatapathState.signals` (بعد تحويل الأسماء لـ camelCase) |
| `active_wires` | `DatapathState.activeWires` |
| `active_components` | `DatapathState.activeComponents` |
| `alu_result` / `memory_output` / `write_back_data` | قيم تعرضها الرسمة |

**ملاحظات:**

- `branch` / `alu_op` / `ext` دول enums، فالـ JSON بيجيلها كنصوص
  (`"Eq"` / `"Add"` / `"Sign"`) مش أرقام.
- `active_wires` و`active_components` جاهزين من الباك — استخدمهم بدل ما تستنتج
  الإضاءة من الإشارات.
- `execute` لسه مش موجودة، فالتوصيل ده لسه نظري؛ دلوقتي جرّب بالكونسول.

> بديل: لو الفريق اتفق على `shared/state.ts`، اربط `subscribe` جوه
> `createDatapath` نفسها، وسيب الـ Data Fetch يحدّث الحالة بس.

6. الـ CSS بتاعك: ضيفه في **آخر** `styles.css` تحت عنوان واضح، أو في ملف
   `app/src/views/datapath.css` واستورده من `datapath.ts` (Vite بيدعم ده).
   الألوان من `:root` بس.

### إشارات الـ Control

موجودة بالفعل في شريط تحت الـ registers، وكل واحدة ليها `data-signal`.
لو عايز تعرضها في رسمتك كمان، استخدم نفس الأسماء:

```ts
const SIGNALS = [
  "regDst", "branch", "memRead", "memToReg",
  "aluOp", "memWrite", "aluSrc", "regWrite", "zero",
] as const;

function setSignal(name: string, value: string | number): void {
  const el = document.querySelector(`[data-signal="${name}"]`);
  if (el) el.textContent = String(value);
}
```

> لو الرسمة فيها نسخة تانية من الإشارات، الأفضل يكون فيه helper واحد
> `setSignals({...})` بيحدّث الاتنين، ومحدش يكتب `querySelector` في كل مكان.

### الحالة المشتركة

الـ Datapath محتاج `pc` و`signals` وقيم الـ registers. **ماتقراش من الـ DOM
ومتستخدمش `window.registerFile` كحل دائم.** اعمل `app/src/shared/state.ts`
(المقترح في القسم 8) وخلّي كل الـ panels تشترك فيه.

### قواعد

1. **مفيش panel بينادي panel تاني مباشرة.**
2. **الـ panels بتتخبى مش بتتشال** — أي state جوه رسمتك بيفضل موجود.
3. **ممنوع hex جديد** في الـ CSS.
4. **ماتعدّلش** ملفات حد تاني. لو محتاج تغيير في `main.ts`، خليه سطر واحد
   واضح.
5. لو محتاج تاب جديد (مثلًا Control)، ضيف زر + section في `index.html` —
   `tabs.ts` هيلقطهم لوحده.

### قبل ما تسلّم

- `tsc --noEmit` بيعدي.
- التاب بيفتح من `#datapath` ومن الكيبورد.
- مفيش console errors.
- الشكل متجاوب (على الأقل مفيش scroll أفقي).

---

## 7) تعليمات فريق الـ **Data Fetch** (ربط الباك)

### نطاقك

تحويل واجهة "الكتابة والضغط" لواجهة بتعرض داتا حقيقية. **ماتعدّلش** في
`register-file.ts` ولا `code-editor.ts` — استخدم الـ API بتاعتهم.

### الملف الموجود

`app/src/data/simulator.ts` — كل نداءات `invoke` بتتجمّع فيه. `parse` موصول
بالفعل:

```ts
import { invoke } from "@tauri-apps/api/core";

export async function parseInstruction(input: string): Promise<string | null> {
  return invoke<string | null>("parse", { input });
}
```

### 1) التحقق — `parse` (موصول ✅)

العقد اللي جاي من الباك:

```ts
const error = await invoke<string | null>("parse", { input: userText });
```

- اسم الـ argument `input`، يعني `{ input: userText }` مش النص لوحده.
- `await` إلزامي.
- **الأخطاء بترجع string، مش بتترمي.** يعني `try/catch` مش هيلقط خطأ
  التحقق.
- `null` معناها صحيح.
- **تعليمة واحدة بس** مدعومة حاليًا.

الاستخدام الحالي جوه `main.ts`:

```ts
try {
  const error = await parseInstruction(program);

  if (error !== null) {
    setError(error);   // أحمر + يمنع التنفيذ
    return;
  }
} catch (cause) {
  setError(String(cause));
  return;
} finally {
  executeButton.disabled = false;
}

window.dispatchEvent(new CustomEvent("app:execute", { detail: { program } }));
```

- التنفيذ كله جوه نافذة Tauri (`npm run tauri dev`).

### 2) التنفيذ — `execute`

مفيش command جاهزة لحد الآن. لما تيجي، الشكل المقترح:

```ts
interface Snapshot {
  registers: number[];                 // 32 قيمة u32
  pc?: number;
  signals?: Record<string, string | number>;
}

export async function executeInstruction(input: string): Promise<Snapshot> {
  return invoke<Snapshot>("execute", { input });
}
```

وبعد ما ترجع:

```ts
function applySnapshot(snapshot: Snapshot): void {
  if (snapshot.registers.length !== 32) {
    throw new Error(`Expected 32 registers, got ${snapshot.registers.length}`);
  }

  registerFile.render({ registers: snapshot.registers });

  if (snapshot.signals) {
    setSignals(snapshot.signals);
  }
}
```

> لو الـ command بترجع array مباشرة (`[u32; 32]`) مش object، استخدم
> `registerFile.render({ registers })` وبس.

### 3) إعادة الضبط — `reset`

دلوقتي الزرار بيعمل `registerFile.reset()` محليًا. لما الباك يجهز، لازم
كمان يصفّر حالة الـ simulator:

```ts
await invoke("reset"); // أو "clear"
registerFile.render({ registers: new Array(32).fill(0) });
setSignals(defaultSignals);
```

> ملاحظة: `simulator/src/mips.rs` فيه `clear()` فاضية حاليًا — يعني حتى لو
> ناديتها مش هتعمل حاجة. ده شغل الباك.

### 4) تحديث الإشارات

```ts
function setSignals(signals: Record<string, string | number>): void {
  for (const [name, value] of Object.entries(signals)) {
    const el = document.querySelector(`[data-signal="${name}"]`);
    if (el) el.textContent = String(value);
  }
}
```

الأسماء المتاحة: `regDst` `branch` `memRead` `memToReg` `aluOp` `memWrite`
`aluSrc` `regWrite` `zero`.

### 5) جانب Rust

`app/src-tauri/src/lib.rs` فيه حاليًا `greet` و`parse` (موصولين). `Cargo.toml`
فيه بالفعل:

```toml
simulator = { path = "../../simulator" }
serde = { version = "1", features = ["derive"] }
```

المتبقي هو `execute` و`reset` وتسجيلهم:

```rust
#[tauri::command]
fn execute(input: String, state: tauri::State<AppState>) -> Snapshot {
    // ...
}

#[tauri::command]
fn reset(state: tauri::State<AppState>) -> Snapshot {
    // ...
}

// وفي run():
.invoke_handler(tauri::generate_handler![greet, parse, execute, reset])
```

### 6) قواعد الداتا (مهمة)

- **32 قيمة بالظبط**، وإلا `render` بيرمي.
- **`$zero` يتبعت** (القيمة 0).
- القيم **`u32`**؛ الواجهة بتعرض signed تحت الـ hex.
- **الترتيب** `0..31` مطابق لـ `Register::index()`.
- أول `render` مابيعملش flash.
- متبعتش `NaN` / `Infinity` / strings.

### 7) قبل ما تسلّم

- `parse` بيتمنع التنفيذ عند الخطأ وبيعرض الرسالة بالأحمر.
- `execute` بيحدّث الـ 32 register + الإشارات.
- `reset` بيصفّر الواجهة والـ simulator.
- `tsc --noEmit` بيعدي.

---

## 8) الحالة المشتركة المقترحة (`shared/state.ts`)

**ليه؟** لما الـ Datapath والـ Data Fetch يشتغلوا، أكتر من panel هتحتاج نفس
الداتا (registers / pc / signals). لو كل واحد قرأ من الـ DOM أو نادى التاني
مباشرة، هيبقى فيه مصدرين للحقيقة ومشاكل مالهاش آخر.

**الفكرة:** مكان واحد فيه الحالة، وأي panel بيسجّل نفسه كـ listener.

```ts
// app/src/shared/state.ts

export interface AppState {
  registers: number[]; // 32
  pc: number;
  signals: Record<string, string | number>;
}

type Listener = (state: AppState) => void;

const state: AppState = {
  registers: new Array(32).fill(0),
  pc: 0,
  signals: {},
};

const listeners = new Set<Listener>();

/** سجّل listener. بيرجّع دالة لإلغاء التسجيل. */
export function subscribe(listener: Listener): () => void {
  listeners.add(listener);
  listener(state);
  return () => listeners.delete(listener);
}

/** حدّث جزء من الحالة وبلّغ الكل. */
export function update(partial: Partial<AppState>): void {
  Object.assign(state, partial);
  for (const listener of listeners) {
    listener(state);
  }
}

export function getState(): Readonly<AppState> {
  return state;
}
```

**طريقة الاستخدام:**

```ts
// في main.ts بعد ما تعمل registerFile
subscribe((state) => {
  registerFile.render({ registers: state.registers });
});

// في data/simulator.ts بعد invoke
update({ registers: snapshot.registers, pc: snapshot.pc, signals: snapshot.signals });
```

كده:

- الـ register file بيتحدث من مكان واحد.
- الـ Datapath بيشترك ويقرأ `pc` و`signals` من غير ما يلمس الـ registers.
- الـ Data Fetch هو الوحيد اللي بيتكلم مع Tauri.

> الملف ده **مش موجود** لحد الآن — أول واحد يحتاجه يعمله. المقترح فوق جاهز
> للنسخ.

---

## 9) قواعد ثابتة للفريق كله

1. **الألوان tokens فقط.** أي لون جديد → `:root` الأول.
2. **`box-sizing: border-box` عام** — متشيلهوش.
3. **الـ panels بتتخبى مش بتتشال.**
4. **مفيش panel بينادي panel تاني مباشرة** — استخدم `shared/state.ts`.
5. **كل panel مسؤول عن الـ section بتاعه بس.**
6. **خليك حريص مع الـ ids الحالية** (`registerFile`، `program-input`،
   `program-status`، `reset-button`، `execute-button`، `view-registers`،
   `view-datapath`) — لو غيّرت واحد، دوّر على كل استخداماته.
7. **TypeScript strict** + `noUnusedLocals` + `noUnusedParameters` — الكود
   لازم يعدي `tsc --noEmit`.
8. **مفيش مكتبات جديدة** من غير اتفاق، عشان حجم التطبيق.

---

## 10) checklist قبل أي تسليم

- [ ] `tsc --noEmit` بيطلع `TYPECHECK OK`.
- [ ] الصفحة بتفتح على `http://localhost:1420` بدون console errors.
- [ ] التابات شغالة (كليك + كيبورد + hash + refresh).
- [ ] الـ 32 register ظاهرين والقيم مش متقطوعة.
- [ ] Execute بيعرض رسالة مناسبة (فاضي / غير موصول).
- [ ] Reset بيرجّع القيم لصفر.
- [ ] مفيش scroll أفقي على عرض 1280 و1024 و768.
- [ ] لو عدّلت في الـ docs، حدّثها مع الكود.

---

## 11) مشاكل شائعة وحلولها

| المشكلة | السبب | الحل |
|---|---|---|
| الصفحة بدون ستايل | فتحتها `file://` | شغّل `npm run dev` وافتح `localhost:1420` |
| `npm` مش شغال | Execution Policy | `npm.cmd` |
| `invoke is not a function` | بتستخدم الإصدار القديم من الـ API | استورد من `@tauri-apps/api/core` |
| `command not found` | الـ command مش مسجلة في `generate_handler!` | سجّلها في `lib.rs` |
| الـ textarea بتدخل تحت الـ registers | `box-sizing` اتشال | رجّع القاعدة العامة |
| القيم بتتقص | الأعمدة ضيقة | الـ breakpoints في `styles.css` |
| الـ flash مش بيظهر | أول `render` | طبيعي — flash يبدأ من التحديث التاني |
| `Expected 32 register values` | الـ array ناقصة/زيادة | ابعت 32 قيمة بالظبط |

---

## 12) قاموس سريع

| المصطلح | معناه هنا |
|---|---|
| **panel / view** | قسم كامل في الصفحة، بيتبدّل بالتابات |
| **token** | متغير لون في `:root` |
| **flash** | الأنيميشن اللي بيظهر لما register يتغير |
| **render** | استبدال حالة الـ 32 register كلها |
| **diff** | مقارنة القيم الجديدة بالقديمة لتحديد اللي يتلوّن |
| **gutter** | عمود أرقام السطور في المحرر |
| **highlight layer** | طبقة الـ `<pre>` الملونة تحت الـ textarea |
| **snapshot** | حالة كاملة من الباك (registers + pc + signals) |
| **signal** | إشارة تحكم من الـ Control Unit (`regWrite` مثلًا) |

---

## الخلاصة

- الواجهة الأساسية جاهزة ومستقلة عن الباك.
- الـ register file عنده عقد واضح (`render` / `setRegister`) وأي داتا بتحترمه
  هتشتغل من غير تعديل في الفرونت.
- الـ Datapath عنده مكان مخصص وتاب شغال — محتاج بس يبني رسمته ويشترك في
  الحالة.
- الـ Data Fetch موصّل `parse` بالفعل، ولسه محتاج `execute` / `reset` +
  `render`.
- **قبل أي شغل جديد: اعمل commit للفرع `front.1`.**
