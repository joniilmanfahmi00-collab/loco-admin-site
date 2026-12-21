// Loco Admin rich text adapter (docs/16-rich-editor-architecture.md).
//
// The editor owns the writing experience; the server owns the content
// contract. This adapter only:
// - initializes exactly one editor per [data-rich-text] element (WeakMap),
// - wires the server-rendered toolbar to editor commands,
// - syncs editor HTML into the named form control on every update,
// - destroys editors when HTMX removes their DOM (beforeCleanupElement).
import { Editor } from "@tiptap/core";
import StarterKit from "@tiptap/starter-kit";
import Underline from "@tiptap/extension-underline";
import Link from "@tiptap/extension-link";

const instances = new WeakMap();

function command(editor, name) {
  switch (name) {
    case "bold":
      return () => editor.chain().focus().toggleBold().run();
    case "italic":
      return () => editor.chain().focus().toggleItalic().run();
    case "underline":
      return () => editor.chain().focus().toggleUnderline().run();
    case "strike":
      return () => editor.chain().focus().toggleStrike().run();
    case "heading1":
      return () => editor.chain().focus().toggleHeading({ level: 1 }).run();
    case "heading2":
      return () => editor.chain().focus().toggleHeading({ level: 2 }).run();
    case "heading3":
      return () => editor.chain().focus().toggleHeading({ level: 3 }).run();
    case "bullet_list":
      return () => editor.chain().focus().toggleBulletList().run();
    case "ordered_list":
      return () => editor.chain().focus().toggleOrderedList().run();
    case "blockquote":
      return () => editor.chain().focus().toggleBlockquote().run();
    case "horizontal_rule":
      return () => editor.chain().focus().setHorizontalRule().run();
    case "link":
      return () => {
        const previous = editor.getAttributes("link").href || "";
        const url = window.prompt("Link URL", previous || "https://");
        if (url === null) return;
        if (url.trim() === "") {
          editor.chain().focus().extendMarkRange("link").unsetLink().run();
          return;
        }
        editor.chain().focus().extendMarkRange("link").setLink({ href: url.trim() }).run();
      };
    case "undo":
      return () => editor.chain().focus().undo().run();
    case "redo":
      return () => editor.chain().focus().redo().run();
    default:
      return null;
  }
}

function active(editor, name) {
  switch (name) {
    case "bold":
      return editor.isActive("bold");
    case "italic":
      return editor.isActive("italic");
    case "underline":
      return editor.isActive("underline");
    case "strike":
      return editor.isActive("strike");
    case "heading1":
      return editor.isActive("heading", { level: 1 });
    case "heading2":
      return editor.isActive("heading", { level: 2 });
    case "heading3":
      return editor.isActive("heading", { level: 3 });
    case "bullet_list":
      return editor.isActive("bulletList");
    case "ordered_list":
      return editor.isActive("orderedList");
    case "blockquote":
      return editor.isActive("blockquote");
    case "link":
      return editor.isActive("link");
    default:
      return false;
  }
}

function refreshToolbar(editor, toolbar) {
  toolbar.querySelectorAll("[data-command]").forEach((button) => {
    const name = button.getAttribute("data-command");
    button.setAttribute("aria-pressed", String(active(editor, name)));
    const run = command(editor, name);
    button.disabled = !run;
  });
}

function initialize(wrapper) {
  if (instances.has(wrapper)) return;
  const control = wrapper.querySelector("textarea[data-editor-input]");
  const content = wrapper.querySelector("[data-editor-content]");
  const toolbar = wrapper.querySelector("[role=toolbar]");
  if (!control || !content || !toolbar) return;

  const editor = new Editor({
    element: content,
    extensions: [
      StarterKit.configure({ heading: { levels: [1, 2, 3] } }),
      Underline,
      Link.configure({ openOnClick: false, autolink: true }),
    ],
    content: control.value,
    editorProps: {
      attributes: {
        class: "rich-text-editor",
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": control.getAttribute("aria-label") || control.name,
      },
    },
    onUpdate({ editor }) {
      // The named control is the single source submitted with the form.
      control.value = editor.getHTML();
      refreshToolbar(editor, toolbar);
    },
    onSelectionUpdate({ editor }) {
      refreshToolbar(editor, toolbar);
    },
  });

  toolbar.querySelectorAll("[data-command]").forEach((button) => {
    button.addEventListener("click", () => {
      const run = command(editor, button.getAttribute("data-command"));
      if (run) run();
    });
  });

  // The editor replaces the visible control; the textarea stays in the DOM
  // (hidden) so the form still submits and the no-JS fallback works. A
  // hidden `required` control cannot be focused by the browser, so the
  // requirement moves to the editor surface (the server re-validates).
  if (control.hasAttribute("required")) {
    control.removeAttribute("required");
    content.setAttribute("aria-required", "true");
  }
  control.classList.add("rich-text-control-hidden");
  wrapper.classList.add("rich-text-ready");
  refreshToolbar(editor, toolbar);
  instances.set(wrapper, editor);
}

function destroy(wrapper) {
  const editor = instances.get(wrapper);
  if (!editor) return;
  editor.destroy();
  instances.delete(wrapper);
  const control = wrapper.querySelector("textarea[data-editor-input]");
  if (control) control.classList.remove("rich-text-control-hidden");
}

function initializeAll(root) {
  const scope = root && root.querySelectorAll ? root : document;
  scope.querySelectorAll("[data-rich-text]").forEach((wrapper) => {
    // Editors inside a detached subtree are never initialized.
    if (wrapper.isConnected) initialize(wrapper);
  });
  if (scope.matches && scope.matches("[data-rich-text]") && scope.isConnected) {
    initialize(scope);
  }
}

document.addEventListener("DOMContentLoaded", () => initializeAll(document));
document.addEventListener("htmx:afterSwap", (event) => initializeAll(event.target));
document.addEventListener("htmx:beforeCleanupElement", (event) => {
  const element = event.target;
  if (element.matches && element.matches("[data-rich-text]")) destroy(element);
  if (element.querySelectorAll) {
    element.querySelectorAll("[data-rich-text]").forEach((wrapper) => destroy(wrapper));
  }
});
