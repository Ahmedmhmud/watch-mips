/**
 * A tiny code editor: a transparent <textarea> layered on top of a highlighted
 * <pre>, plus a line-number gutter.
 *
 * Why a textarea and not contenteditable: the textarea keeps native editing,
 * selection, undo/redo, IME and accessibility for free. We only paint a
 * colored copy of the same text underneath it, so the two layers must use the
 * exact same font metrics, padding, line-height and white-space (see the
 * `.code-editor__*` rules in styles.css).
 *
 * Supported highlighting: MIPS comments (# ...), registers ($t0, $sp, ...),
 * numbers (decimal and 0x...), mnemonics, and `label:` definitions.
 */

const MIPS_MNEMONICS = [
  "add",
  "addi",
  "and",
  "andi",
  "beq",
  "bne",
  "div",
  "j",
  "jal",
  "jr",
  "la",
  "li",
  "lw",
  "mfhi",
  "mflo",
  "move",
  "mult",
  "nor",
  "nop",
  "or",
  "ori",
  "sll",
  "sllv",
  "slt",
  "slti",
  "sra",
  "srav",
  "srl",
  "srlv",
  "sub",
  "sw",
  "syscall",
  "xor",
  "xori",
];

const TOKEN = new RegExp(
  [
    // 1: comment to end of line
    "(#[^\\n]*)",
    // 2: register name or number
    "(\\$(?:zero|at|v[01]|a[0-3]|t\\d|s[0-7]|k[01]|gp|sp|fp|ra|\\d+))",
    // 3: number
    "\\b(0x[0-9a-fA-F]+|\\d+)\\b",
    // 4: mnemonic
    `\\b(${MIPS_MNEMONICS.join("|")})\\b`,
  ].join("|"),
  "gi",
);

const LABEL = /^(\s*)([A-Za-z_][\w.]*)(:)/;

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function highlightLine(line: string): string {
  let html = "";
  let start = 0;

  const label = LABEL.exec(line);
  if (label) {
    html += escapeHtml(label[1]);
    html += `<span class="tok-label">${escapeHtml(label[2])}</span>`;
    html += `<span class="tok-punct">:</span>`;
    start = label[0].length;
  }

  const rest = line.slice(start);
  let last = 0;
  let match: RegExpExecArray | null;

  TOKEN.lastIndex = 0;
  while ((match = TOKEN.exec(rest)) !== null) {
    html += escapeHtml(rest.slice(last, match.index));

    const className = match[1]
      ? "tok-comment"
      : match[2]
        ? "tok-reg"
        : match[3]
          ? "tok-num"
          : "tok-op";

    html += `<span class="${className}">${escapeHtml(match[0])}</span>`;
    last = match.index + match[0].length;
  }

  html += escapeHtml(rest.slice(last));
  return html;
}

export interface CodeEditor {
  /** Repaints the highlight and line numbers. Call after setting `.value`. */
  refresh(): void;
}

/**
 * Wires up the highlight layer for `textarea`. The markup contract is:
 *
 *   <div class="code-editor">
 *     <pre class="code-editor__gutter" aria-hidden="true"></pre>
 *     <div class="code-editor__surface">
 *       <pre class="code-editor__highlight" aria-hidden="true"><code></code></pre>
 *       <textarea class="code-editor__input" wrap="off"></textarea>
 *     </div>
 *   </div>
 */
export function setupCodeEditor(textarea: HTMLTextAreaElement): CodeEditor {
  const editor = textarea.closest<HTMLElement>(".code-editor");
  const highlight = editor?.querySelector<HTMLElement>(".code-editor__highlight");
  const gutter = editor?.querySelector<HTMLElement>(".code-editor__gutter");

  if (!editor || !highlight || !gutter) {
    return { refresh: () => {} };
  }

  function refresh(): void {
    const lines = textarea.value.split("\n");

    // A trailing newline keeps the last (possibly empty) line visible, so the
    // highlight layer stays exactly as tall as the textarea content.
    highlight!.innerHTML = `${lines.map(highlightLine).join("\n")}\n`;
    gutter!.textContent = `${lines.map((_, index) => index + 1).join("\n")}\n`;
  }

  function syncScroll(): void {
    highlight!.scrollTop = textarea.scrollTop;
    highlight!.scrollLeft = textarea.scrollLeft;
    gutter!.scrollTop = textarea.scrollTop;
  }

  textarea.addEventListener("input", refresh);
  textarea.addEventListener("scroll", syncScroll);

  // Tab inserts spaces instead of moving focus out of the editor.
  textarea.addEventListener("keydown", (event) => {
    if (event.key !== "Tab" || event.shiftKey) {
      return;
    }
    event.preventDefault();
    textarea.setRangeText("  ", textarea.selectionStart, textarea.selectionEnd, "end");
    refresh();
  });

  refresh();
  return { refresh };
}
