import Markdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";

interface MarkdownTextProps {
  children: string;
  /** Called instead of navigating the webview away when a link is clicked. */
  onLinkClick?: (href: string) => void;
}

/** Renders markdown. Raw HTML is escaped and unsafe URLs are dropped by default. */
export function MarkdownText({ children, onLinkClick }: MarkdownTextProps) {
  const components: Components = {
    h1: ({ node: _node, ...props }) => (
      <h1 className="mb-2 text-xl font-bold" {...props} />
    ),
    h2: ({ node: _node, ...props }) => (
      <h2 className="mb-2 text-lg font-bold" {...props} />
    ),
    h3: ({ node: _node, ...props }) => (
      <h3 className="mb-1 text-base font-semibold" {...props} />
    ),
    p: ({ node: _node, ...props }) => <p className="mb-2" {...props} />,
    ul: ({ node: _node, ...props }) => (
      <ul className="mb-2 list-disc pl-5" {...props} />
    ),
    ol: ({ node: _node, ...props }) => (
      <ol className="mb-2 list-decimal pl-5" {...props} />
    ),
    blockquote: ({ node: _node, ...props }) => (
      <blockquote className="mb-2 border-l-2 border-current/30 pl-3 italic" {...props} />
    ),
    code: ({ node: _node, ...props }) => (
      <code className="rounded bg-black/10 px-1 font-mono text-[0.85em]" {...props} />
    ),
    pre: ({ node: _node, ...props }) => (
      <pre className="mb-2 overflow-auto rounded bg-black/10 p-2 [&_code]:bg-transparent [&_code]:p-0" {...props} />
    ),
    hr: ({ node: _node, ...props }) => (
      <hr className="my-3 border-current/20" {...props} />
    ),
    table: ({ node: _node, ...props }) => (
      <table className="mb-2 border-collapse text-left" {...props} />
    ),
    th: ({ node: _node, ...props }) => (
      <th className="border border-current/20 px-2 py-1 font-semibold" {...props} />
    ),
    td: ({ node: _node, ...props }) => (
      <td className="border border-current/20 px-2 py-1" {...props} />
    ),
    a: ({ node: _node, href, ...props }) => (
      <a
        className="underline underline-offset-2"
        href={href}
        onClick={(event) => {
          // Never let the note webview navigate away from the app.
          event.preventDefault();
          event.stopPropagation();
          if (href && onLinkClick) onLinkClick(href);
        }}
        {...props}
      />
    ),
  };

  return (
    <div className="text-sm leading-relaxed break-words">
      <Markdown remarkPlugins={[remarkGfm]} components={components}>
        {children}
      </Markdown>
    </div>
  );
}
