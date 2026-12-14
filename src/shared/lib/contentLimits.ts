import { Extension } from "@tiptap/core";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import { Plugin, PluginKey } from "@tiptap/pm/state";

/** Counts visible characters as code points, so an emoji counts as one. */
export function countCharacters(doc: ProseMirrorNode): number {
  return Array.from(doc.textContent).length;
}

/** Counts paragraphs, headings, list items, and other text blocks. */
export function countBlocks(doc: ProseMirrorNode): number {
  let blocks = 0;
  doc.descendants((node) => {
    if (node.isTextblock) blocks += 1;
  });
  return blocks;
}

interface ContentLimitsOptions {
  maxCharacters: number;
  maxBlocks: number;
  /** Called when a change was refused for exceeding a limit. */
  onReject?: () => void;
}

/**
 * Refuses (never truncates) any change that pushes the document past a limit.
 * A change that does not make an over-limit document bigger is still allowed,
 * so older, longer content stays editable and can be shortened.
 */
export const ContentLimits = Extension.create<ContentLimitsOptions>({
  name: "contentLimits",

  addOptions() {
    return {
      maxCharacters: Infinity,
      maxBlocks: Infinity,
      onReject: undefined,
    };
  },

  addProseMirrorPlugins() {
    const { maxCharacters, maxBlocks, onReject } = this.options;

    return [
      new Plugin({
        key: new PluginKey("contentLimits"),
        filterTransaction(transaction, state) {
          if (!transaction.docChanged) return true;
          const grewPastCharacters =
            countCharacters(transaction.doc) > maxCharacters &&
            countCharacters(transaction.doc) > countCharacters(state.doc);
          const grewPastBlocks =
            countBlocks(transaction.doc) > maxBlocks &&
            countBlocks(transaction.doc) > countBlocks(state.doc);
          if (grewPastCharacters || grewPastBlocks) {
            onReject?.();
            return false;
          }
          return true;
        },
      }),
    ];
  },
});
