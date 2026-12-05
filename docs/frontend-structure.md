# Frontend structure

> الصورة الكاملة للتسليم (كل ملف بيعمل إيه + تعليمات الفريقين) في
> [`handoff.md`](./handoff.md).

## الملفات

| الملف | المسؤولية |
|---|---|
| `app/index.html` | الهيدر + شريط التابات + حاويات الـ views |
| `app/src/main.ts` | يشغّل التابات + يبني الـ register file + أزرار Instruction |
| `app/src/layout/tabs.ts` | متحكم تابات عام (مش عارف حاجة عن المحتوى) |
| `app/src/register-file.ts` | شبكة الـ 32 register + الـ API |
| `app/src/code-editor.ts` | محرر سطر الأوامر: ترقيم سطور + تلوين MIPS |
| `app/src/data/simulator.ts` | كل نداءات Tauri (`invoke`) — حاليًا `parse` |
| `app/src/views/datapath.ts` | مكان شغل الـ Datapath — مثبّت وجاهز، عدّل جواه |
| `app/src/styles.css` | tokens الألوان + layout + ستايل الـ register والكود |

## الـ Views الحالية

| View | الـ hash | الحالة |
|---|---|---|
| Registers | `#registers` | Instruction (شمال) + الـ register file (يمين) + شريط الـ control (تحت) |
| Datapath | `#datapath` | scaffold جاهز ومتوصّل — الرسمة نفسها لسه |

الـ hash هو مصدر الحقيقة: `http://localhost:1420/#datapath` بيفتح تاب Datapath
مباشرة، والـ refresh بيفضل عليه.

> تاب Datapath متثبّت من `app/src/views/datapath.ts` مرة واحدة عند التحميل.
> التاب بيخفي/يظهر `#view-datapath` بس، ومش بيبعت أي داتا للـ view. جرّب من
> الكونسول: `datapath.update({ pc: 0x00400000, signals: { regWrite: 1 } })`.

## layout تاب Registers

```
┌──────────────────────────────────────────────────────────────┐
│ Instruction (شمال)        │ Register file (يمين)             │
│  ┌─────────────────────┐  │  ┌────────────────────────────┐  │
│  │ 1 │ add $t0, ...    │  │  │ 0..31 (8 أعمدة × 4 صفوف)   │  │
│  └─────────────────────┘  │  └────────────────────────────┘  │
│  [Reset] [Execute]        │                                  │
├──────────────────────────────────────────────────────────────┤
│ CONTROL  RegDst 0  Branch 0  MemRead 0 ...                   │
└──────────────────────────────────────────────────────────────┘
```

### محرر الـ Instruction

`app/src/code-editor.ts` بيحوّل أي `<textarea>` جوه الـ markup ده لمحرر
بترقيم سطور وتلوين:

```html
<div class="code-editor">
  <pre class="code-editor__gutter" aria-hidden="true"></pre>
  <div class="code-editor__surface">
    <pre class="code-editor__highlight" aria-hidden="true"><code></code></pre>
    <textarea id="program-input" class="code-editor__input" wrap="off"></textarea>
  </div>
</div>
```

- الفكرة: الـ textarea نصها **شفاف**، وفوق منها طبقة `<pre>` ملونة بنفس
  الـ font والـ padding. أي تعديل بيحدّث الطبقة الملونة فورًا.
- التلوين بيدعم: التعليقات `# ...`، الـ registers `$t0`، الأرقام
  (`42` / `0x10`)، أسماء التعليمات (`add`, `lw`, `beq` ...)، والـ labels
  (`loop:`).
- ألوان الكود كلها tokens في `:root`: `--color-code-op` `--color-code-reg`
  `--color-code-num` `--color-code-comment` `--color-code-label`.
- `Tab` بيدخل مسافتين بدل ما ينقل الفوكس.
- لما تحتاج تحط قيمة برمجيًا: `input.value = "..."; input.dispatchEvent(new Event("input"))`.
- لو الاسم رجع **Program** في المستقبل: بدّل نص الـ label بس؛ المحرر شغال
  مع أي عدد سطور والـ scroll متزامن مع أرقام السطور.
- الـ ids سايبها `program-input` / `program-status` عن قصد، عشان لو الاسم رجع
  Program مفيش حاجة تتغير في الكود.

- كل الإشارات في الشريط السفلي لها `data-signal="<name>"`، فأي كود يقدر
  يحدّثها بـ `document.querySelector('[data-signal="regWrite"]').textContent = "1"`.
- أسماء الإشارات: `regDst` `branch` `memRead` `memToReg` `aluOp` `memWrite`
  `aluSrc` `regWrite` `zero`.
- زرار **Execute** بيعمل dispatch لـ `CustomEvent("app:execute", { detail: { program } })`
  على `window`. ده الـ hook الوحيد المطلوب لتوصيل الـ simulator:

  ```ts
  window.addEventListener("app:execute", (event) => {
    const { program } = (event as CustomEvent<{ program: string }>).detail;
    // invoke("execute", { program }) ثم registerFile.render({ registers })
  });
  ```

- زرار **Reset** بينادي `registerFile.reset()` وبيكتب رسالة في `#program-status`.

### رسائل الحالة

`#program-status` عنصر `<output aria-live="polite">`. عشان تعرض خطأ تحقق:

```ts
const status = document.querySelector<HTMLOutputElement>("#program-status")!;
status.classList.add("is-error");   // لون --color-danger
status.textContent = error;          // نص الخطأ الراجع من parse
```

قبل عرض رسالة نجاح/عادية: `status.classList.remove("is-error")`.

## التحقق من البرنامج (parse) — موصول ✅

الـ contract اللي جاي من الباك:

```ts
// Command: parse
// Arguments: { input: string }
// Returns: null if valid, error string if invalid.
import { invoke } from "@tauri-apps/api/core";

const error = await invoke<string | null>("parse", { input: userText });
```

**الوضع الحالي:**

- كل نداءات Tauri في `app/src/data/simulator.ts`:

  ```ts
  export async function parseInstruction(input: string): Promise<string | null>;
  ```

- زرار Execute في `main.ts` بينادي `parseInstruction` قبل التنفيذ.
- لو رجّع نص → بيتعرض في `#program-status` بالأحمر (`is-error`) والتنفيذ بيتمنع.
- لو رجّع `null` → بيبعت `app:execute` وبيقول إن الـ simulator لسه مش موصول.

قواعد مهمة:

- الـ argument اسمه `input`، يعني `{ input: userText }` مش النص لوحده.
- لازم `await`.
- الأخطاء بترجع string، مش بتترمي.
- تعليمة واحدة بس مدعومة في كل مرة.
- `parse` بيشتغل جوه نافذة Tauri (`npm run tauri dev`).

## إضافة تاب جديد

مش محتاج تلمس `tabs.ts`. ضيف حاجتين في `index.html`:

```html
<!-- 1) الزر -->
<button
  class="tab"
  type="button"
  role="tab"
  id="tab-control"
  aria-controls="view-control"
  aria-selected="false"
  data-view="control"
>
  Control
</button>

<!-- 2) الحاوية -->
<section
  class="view"
  id="view-control"
  role="tabpanel"
  aria-labelledby="tab-control"
  hidden
>
  ...
</section>
```

`setupTabs` بيلقط أي `[role="tab"]` و`[role="tabpanel"]` أوتوماتيك.

## قواعد مهمة

1. **الـ panels بتتخبى مش بتتشال.** لما تتنقل بين التابات، الـ state بيفضل
   زي ما هو (قيم الـ registers، الـ scroll، إلخ). لو محتاج تحمّل داتا أول ما
   التاب يفتح، اعملها بنفسك.
2. **مفيش panel بينادي panel تاني مباشرة.** لما تحتاج حالة مشتركة
   (registers / pc / signals)، اعمل `shared/state.ts` وخلّي الكل يشترك فيه.
3. **كل panel مستقل.** اللي بيشتغل على الـ datapath يعدّل
   `#view-datapath` بس، ومش محتاج يفهم `register-file.ts`.
4. **الألوان من الـ tokens بس.** استخدم `var(--color-...)` ومتكتبش hex
   جديد في الـ components.
5. **`box-sizing: border-box` عام.** أي عنصر بـ `width: 100%` جوه grid مش
   هيتعدى عموده، فمتحتاجش تحسب الـ padding يدوي.

## الاختصارات

- `ArrowLeft` / `ArrowRight` / `Home` / `End` بينقلوا بين التابات.
- كل تاب له `aria-selected` و`aria-controls` و`tabindex` صحيح.
