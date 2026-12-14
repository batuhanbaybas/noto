import { JSDOM } from "jsdom";
const dom = new JSDOM("<!doctype html><div id='e'></div>", { pretendToBeVisual: true });
for (const k of ["window","document","navigator","Node","HTMLElement","Element","DOMParser","MutationObserver","getComputedStyle","requestAnimationFrame","Range","Selection","KeyboardEvent","Event"]) {
  try { Object.defineProperty(globalThis, k, { value: dom.window[k], configurable: true, writable: true }); } catch {}
}
const { Editor } = await import("@tiptap/core");
const StarterKit = (await import("@tiptap/starter-kit")).default;
const { Markdown } = await import("@tiptap/markdown");
const Emoji = (await import("@tiptap/extension-emoji")).default;
const { CharacterCount } = await import("@tiptap/extensions");

function make(content, limit) {
  return new Editor({
    element: dom.window.document.getElementById("e"),
    extensions: [StarterKit, Markdown, Emoji, ...(limit ? [CharacterCount.configure({ limit })] : [])],
    content, contentType: "markdown",
  });
}
let e = make("# Hi **bold** ~~gone~~ 😀 :smile: text\n\n- [ ] a\n- b");
console.log("MD:", JSON.stringify(e.getMarkdown()));
console.log("JSON types:", JSON.stringify(e.getJSON()).match(/"type":"[a-zA-Z]+"/g)?.join(","));
e.commands.insertContent("😀", { contentType: "markdown" });
console.log("after native emoji insert MD:", JSON.stringify(e.getMarkdown()));
e.commands.insertContent(":joy:", { contentType: "markdown" });
console.log("after :joy: insertContent MD:", JSON.stringify(e.getMarkdown()));
console.log("text:", JSON.stringify(e.getText()));

// character count: initial longer than limit, then insert
let c = make("x".repeat(30), 20);
console.log("autoTrim initial len:", c.storage.characterCount.characters());
c.commands.insertContent("y".repeat(10));
console.log("after insert over limit:", c.storage.characterCount.characters());
let d = make("short", 10);
d.commands.insertContent("0123456789ABC");
console.log("insert 13 into 5/10 ->", d.storage.characterCount.characters(), JSON.stringify(d.getText()));
// emoji counted?
let f = make("😀😀😀", 10);
console.log("3 emoji chars:", f.storage.characterCount.characters());
process.exit(0);
