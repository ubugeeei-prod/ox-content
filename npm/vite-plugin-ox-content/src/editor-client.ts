/// <reference lib="dom" />
/** Self-contained browser entry, included only on editable pages. */
export function mountEditor(original: string, file: string, visual: boolean, endpoint: string) {
  const host = document.createElement("div");
  host.className = "ox-page-editor";
  document.body.append(host);
  const root = host.attachShadow({ mode: "open" });
  root.innerHTML = `<style>
    :host{font:15px/1.6 system-ui;color-scheme:light dark}
    dialog{box-sizing:border-box;width:min(900px,94vw);height:86vh;border:1px solid #8886;border-radius:12px;color:CanvasText;background:Canvas;padding:20px}
    dialog[open]{display:flex;flex-direction:column;gap:12px}
    dialog::backdrop{background:#1118}
    nav,footer{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
    button{font:inherit;color:inherit;cursor:pointer;background:Canvas;border:1px solid #8888;border-radius:6px;padding:4px 10px}
    button:disabled{opacity:.5;cursor:default}
    #open{position:fixed;right:18px;bottom:18px;z-index:99;background:#1856ba;color:white;box-shadow:0 2px 10px #0002}
    article,textarea,pre{flex:1;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;border:1px solid #8886;border-radius:8px;padding:1em;margin:0}
    article{font-size:17px}article>*{margin:.3em 0;min-height:1.5em}
    blockquote{padding-left:1em;border-left:3px solid #8888}li{margin-left:1.5em}
    textarea,pre{font:14px/1.6 monospace}#status{margin-left:auto} [hidden]{display:none!important}
    del,ins{display:block;text-decoration:none}del{background:#e9414126}ins{background:#00bc5926}
  </style>
  <button id="open">Edit page</button>
  <dialog aria-label="Edit page">
    <nav><strong></strong><button id="mode">Markdown</button><span id="tools">
    <button id="bold" aria-label="Bold"><b>B</b></button>
    <button id="italic" aria-label="Italic"><i>I</i></button>
    <button id="heading">H2</button><button id="paragraph">¶</button></span>
    <button id="close">Close</button></nav>
    <article role="textbox" aria-label="Visual editor" aria-multiline="true" contenteditable="true"></article>
    <textarea aria-label="Markdown" spellcheck="false"></textarea>
    <pre aria-label="Changes" hidden></pre>
    <footer><button id="save">Download .md</button><button id="review">Review changes</button>
    <button id="send" hidden>Create draft PR</button><span id="status" role="status"></span></footer>
  </dialog>`;
  const get = (selector: string) => root.querySelector<HTMLElement>(selector)!;
  const dialog = root.querySelector("dialog")!;
  const area = root.querySelector("textarea")!;
  const article = get("article");
  const diff = get("pre");
  const status = get("#status");
  get("strong").textContent = file;
  let rich = visual;
  let current = original;
  let reviewing = false;
  let sending = false;
  const newline = original.includes("\r\n") ? "\r\n" : "\n";
  // Keep unmodified lines verbatim, including metadata and extended syntax.
  const lines = new WeakMap<Node, { source: string; html: string; tag: string }>();
  function draw() {
    article.replaceChildren();
    let fence = "";
    let metadata = false;
    for (const [index, line] of current.split(/\r?\n/u).entries()) {
      if (index === 0 && line === "---") metadata = true;
      const marker = /^\s*(`{3,}|~{3,})/u.exec(line)?.[1];
      const literal = metadata || Boolean(marker || fence);
      if (marker && (!fence || marker.startsWith(fence))) fence = fence ? "" : marker;
      if (index > 0 && metadata && /^(---|\.\.\.)$/u.test(line)) metadata = false;
      const prefix = literal ? "" : (/^(?:#{1,6} |[-*+] |> )/u.exec(line)?.[0] ?? "");
      const tag = literal
        ? "div"
        : prefix.startsWith("#")
          ? "h" + (prefix.length - 1)
          : prefix === "> "
            ? "blockquote"
            : prefix
              ? "li"
              : "p";
      const row = document.createElement(tag);
      if (literal) row.style.fontFamily = "monospace";
      const body = line.slice(prefix.length);
      for (const part of literal ? [body] : body.split(/(\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`)/gu)) {
        const n = part.startsWith("**") && part.endsWith("**") && part.length > 4 ? 2 : 1;
        if (
          !literal &&
          part.length > 2 &&
          (part[0] === "*" || part[0] === "`") &&
          part.endsWith(part[0])
        ) {
          const span = document.createElement(part[0] === "`" ? "code" : n === 2 ? "strong" : "em");
          span.textContent = part.slice(n, -n);
          row.append(span);
        } else if (part) row.append(part);
      }
      if (!row.hasChildNodes()) row.append(document.createElement("br"));
      lines.set(row, { source: line, html: row.innerHTML, tag: row.tagName });
      article.append(row);
    }
  }
  function markdown(node: Node): string {
    if (!(node instanceof HTMLElement)) return node.textContent ?? "";
    const old = lines.get(node);
    if (old && old.html === node.innerHTML && old.tag === node.tagName) return old.source;
    const tag = node.tagName;
    if (tag === "BR") return node.parentNode?.childNodes.length === 1 ? "" : newline;
    const text = Array.from(node.childNodes, markdown).join("");
    if (/^H[1-6]$/u.test(tag)) return "#".repeat(Number(tag[1])) + " " + text;
    if (tag === "LI") return (old?.source.slice(0, 2) ?? "- ") + text;
    if (tag === "BLOCKQUOTE") return "> " + text;
    const mark =
      tag === "STRONG" || tag === "B"
        ? "**"
        : tag === "I" || tag === "EM"
          ? "*"
          : tag === "CODE"
            ? "`"
            : "";
    return mark + text + mark;
  }
  function capture() {
    if (reviewing) return;
    current = rich
      ? Array.from(article.childNodes, markdown).join(newline)
      : area.value.replaceAll("\n", newline);
  }
  function show() {
    area.hidden = reviewing || rich;
    article.hidden = reviewing || !rich;
    diff.hidden = !reviewing;
    get("#tools").hidden = article.hidden;
    get("#mode").hidden = !visual || reviewing;
    get("#mode").textContent = rich ? "Markdown" : "Visual";
    get("#review").textContent = reviewing ? "Back to editing" : "Review changes";
    get("#send").hidden = !reviewing || !endpoint || original === current;
    if (!reviewing) {
      if (rich) draw();
      else area.value = current;
    }
  }
  function review() {
    diff.replaceChildren();
    const before = original.split(/\r?\n/u),
      after = current.split(/\r?\n/u);
    let start = 0,
      end = 0;
    while (start < before.length && before[start] === after[start]) start++;
    while (
      end < Math.min(before.length, after.length) - start &&
      before.at(-end - 1) === after.at(-end - 1)
    )
      end++;
    if (current === original) diff.textContent = "No changes";
    else {
      diff.append("@@ line " + (start + 1) + " @@\n");
      for (const [tag, sign, rows] of [
        ["del", "− ", before],
        ["ins", "+ ", after],
      ] as const) {
        const block = document.createElement(tag);
        block.textContent = rows
          .slice(start, rows.length - end)
          .map((line) => sign + line)
          .join("\n");
        diff.append(block);
      }
    }
  }
  let initialized = false;
  const open = () => {
    if (!initialized) {
      show();
      initialized = true;
    }
    dialog.showModal();
  };
  get("#open").onclick = open;
  const github = document.querySelector<HTMLAnchorElement>(
    '.ox-edit-this-page a[href^="https://github.com/"]',
  );
  if (github && !document.body.classList.contains("ox-hide-edit-link")) {
    const inline = document.createElement("button");
    inline.type = "button";
    inline.textContent = visual ? "Edit visually" : "Suggest changes";
    inline.onclick = open;
    github.before(inline, " ");
    get("#open").hidden = true;
  }
  get("#close").onclick = () => dialog.close();
  get("#mode").onclick = () => {
    capture();
    rich = !rich;
    show();
  };
  get("#review").onclick = () => {
    if (sending) return;
    capture();
    reviewing = !reviewing;
    if (reviewing) review();
    show();
  };
  for (const id of ["bold", "italic", "heading", "paragraph"]) {
    get("#" + id).onmousedown = (event) => event.preventDefault();
    get("#" + id).onclick = () => {
      article.focus();
      if (id === "heading" || id === "paragraph")
        document.execCommand("formatBlock", false, id === "heading" ? "h2" : "p");
      else document.execCommand(id);
    };
  }
  article.onpaste = (event) => {
    event.preventDefault();
    document.execCommand("insertText", false, event.clipboardData?.getData("text/plain") ?? "");
  };
  article.ondrop = (event) => event.preventDefault();
  get("#save").onclick = () => {
    capture();
    const a = document.createElement("a");
    a.download = file.split("/").pop() || "page.md";
    a.href = URL.createObjectURL(new Blob([current], { type: "text/markdown;charset=utf-8" }));
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  get("#send").onclick = async () => {
    if (!endpoint || sending || !reviewing || current === original) return;
    sending = true;
    status.textContent = "Creating draft…";
    try {
      const response = await fetch(endpoint, {
        method: "POST",
        mode: "same-origin",
        redirect: "error",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ file, original, markdown: current }),
      });
      if (!response.ok) {
        status.textContent =
          response.status === 409
            ? "Source changed. Reload before editing."
            : response.status === 401
              ? "Sign in to submit."
              : "Submission failed.";
        return;
      }
      const result = (await response.json()) as { url: string };
      const link = document.createElement("a");
      if (!/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/pull\/\d+$/u.test(result.url))
        throw new Error();
      link.href = result.url;
      link.textContent = "View pull request";
      status.replaceChildren(link);
      get("#send").hidden = true;
    } catch {
      status.textContent = "Submission failed.";
    } finally {
      sending = false;
    }
  };
}
