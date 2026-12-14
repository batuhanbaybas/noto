import { JSDOM } from "jsdom";
const dom = new JSDOM("<!doctype html><div id='e'></div>", { pretendToBeVisual: true });
for (const k of ["window","document","navigator","Node","HTMLElement","Element","DOMParser","MutationObserver","getComputedStyle","requestAnimationFrame","Range","Selection","KeyboardEvent","Event"]) {
  try { Object.defineProperty(globalThis, k, { value: dom.window[k], configurable: true, writable: true }); } catch {}
}
const { Editor, Extension } = await import("@tiptap/core");
const StarterKit = (await import("@tiptap/starter-kit")).default;
const { Markdown } = await import("@tiptap/markdown");
const { TaskList, TaskItem } = await import("@tiptap/extension-list");
const { CharacterCount } = await import("@tiptap/extensions");
const ext = (limit) => [StarterKit.configure({ link: { openOnClick: false } }), TaskList, TaskItem, Markdown,
  CharacterCount.configure({ limit, textCounter: (t) => Array.from(t).length })];
const make = (md, limit = 200) => new Editor({ element: dom.window.document.getElementById("e"), extensions: ext(limit), content: md, contentType: "markdown" });

const samples = [
  "plain text",
  "# Title\n\nSome **bold** and *it* and ~~del~~ and `code`",
  "- a\n- b\n- c",
  "1. one\n2. two",
  "- [ ] todo\n- [x] done",
  "> quote\n\n[link](https://example.com) 😀🎉",
  "line1\nline2",
];
for (const s of samples) {
  const a = make(s).getMarkdown();
  const b = make(a).getMarkdown();
  console.log(JSON.stringify(s), "=>", JSON.stringify(a), a === b ? "STABLE" : "UNSTABLE -> " + JSON.stringify(b));
}
const e = make("😀😀😀");
console.log("3 emoji count:", e.storage.characterCount.characters());
const f = make("x".repeat(195));
f.commands.insertContent("y".repeat(10));
console.log("paste 10 into 195/200 ->", f.storage.characterCount.characters());
f.commands.insertContent("y".repeat(5));
console.log("insert 5 -> ", f.storage.characterCount.characters());
process.exit(0);
