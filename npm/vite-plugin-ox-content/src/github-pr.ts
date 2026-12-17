import { Buffer } from "node:buffer";
import { randomUUID } from "node:crypto";

export interface GitHubPullRequestOptions {
  /** Canonical origin of the editor, e.g. https://docs.example.com */
  origin: string;
  /** Server-controlled upstream owner/repository. */
  repository: string;
  branch?: string;
  /** Map published srcDir-relative filenames to repository paths. */
  files: ReadonlyMap<string, string>;
  /** Resolve the authenticated user's GitHub credential from a server-side session.
   * Supply forkOwner to push the branch to their existing same-name fork. */
  authenticate(request: Request): Promise<{ token: string; forkOwner?: string } | null>;
}

const validName = /^(?!\.{1,2}$)[\w.-]+$/u;
function validPath(path: string) {
  return (
    /\.(?:md|mdx|mdc|markdown)$/iu.test(path) &&
    !path.includes("\\") &&
    !path.includes("\0") &&
    path.split("/").every((part) => part && !part.startsWith("."))
  );
}

/** Mount at ssg.pullRequest.endpoint on the authenticated application server. */
export function createGitHubPullRequestHandler(options: GitHubPullRequestOptions) {
  const { repository, branch = "main", files } = options;
  const [owner, repo] = repository.split("/");
  if (
    repository.split("/").length !== 2 ||
    !owner ||
    !repo ||
    !validName.test(owner) ||
    !validName.test(repo)
  ) {
    throw new Error("Expected owner/repository");
  }
  const origin = new URL(options.origin).origin;
  return async (request: Request): Promise<Response> => {
    const fail = (status: number) => new Response(null, { status });
    if (request.method !== "POST") return fail(405);
    if (request.headers.get("origin") !== origin) return fail(403);
    if (request.headers.get("content-type")?.split(";")[0].trim() !== "application/json")
      return fail(415);
    const user = await options.authenticate(request);
    if (!user?.token) return fail(401);
    const token = user.token;
    const body = (await request.json().catch(() => null)) as Record<string, unknown> | null;
    if (
      !body ||
      typeof body.file !== "string" ||
      typeof body.markdown !== "string" ||
      typeof body.original !== "string"
    )
      return fail(400);
    const path = files.get(body.file);
    if (!path || !validPath(path)) return fail(403);
    if (body.markdown === body.original) return fail(422);
    if (Buffer.byteLength(body.markdown) > 1_000_000) return fail(413);
    const fork = user.forkOwner;
    if (fork && !validName.test(fork)) return fail(403);
    const target = fork ? fork + "/" + repo : repository;
    const head = "docs/edit-" + randomUUID();
    const title = "docs: update " + path;
    const file = "/contents/" + path.split("/").map(encodeURIComponent).join("/");
    async function api(repository: string, resource: string, method = "GET", data?: object) {
      const res = await fetch("https://api.github.com/repos/" + repository + resource, {
        method,
        redirect: "error",
        headers: {
          Accept: "application/vnd.github+json",
          Authorization: "Bearer " + token,
          "Content-Type": "application/json",
          "User-Agent": "ox-content-editor",
        },
        body: data ? JSON.stringify(data) : undefined,
      });
      if (!res.ok) throw new Error(String(res.status));
      return (await res.json()) as Record<string, unknown>;
    }
    try {
      // Pin the comparison and new branch to the very same upstream commit.
      const base = await api(repository, "/commits/" + encodeURIComponent(branch));
      if (typeof base.sha !== "string") return fail(502);
      const original = await api(repository, file + "?ref=" + encodeURIComponent(base.sha));
      if (
        original.type !== "file" ||
        original.encoding !== "base64" ||
        typeof original.content !== "string" ||
        typeof original.sha !== "string"
      )
        return fail(409);
      if (!Buffer.from(original.content, "base64").equals(Buffer.from(body.original)))
        return fail(409);
      await api(target, "/git/refs", "POST", { ref: "refs/heads/" + head, sha: base.sha });
      await api(target, file, "PUT", {
        message: title,
        content: Buffer.from(body.markdown).toString("base64"),
        sha: original.sha,
        branch: head,
      });
      const pr = await api(repository, "/pulls", "POST", {
        head: fork ? fork + ":" + head : head,
        base: branch,
        title,
        draft: true,
      });
      return Response.json({ url: pr.html_url }, { status: 201 });
    } catch (error) {
      const code = error instanceof Error ? Number(error.message) : 0;
      return fail([401, 403, 409, 422].includes(code) ? code : 502);
    }
  };
}
