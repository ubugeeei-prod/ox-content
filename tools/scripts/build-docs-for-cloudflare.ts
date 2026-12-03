import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { prepareCloudflareBuildOutput } from "../deploy/build-output.ts";
import { run } from "./cloudflare-cli.ts";
import { prepareDocsDeployment } from "./prepare-docs-deployment.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

export async function buildDocsForCloudflare(): Promise<void> {
  // The release NAPI build provides the native code used by the site. Building
  // every debug CLI first duplicates compilation inside Workers Builds' limit.
  for (const task of ["build:napi", "build:npm", "build:docs", "build:playground", "doc:cargo"]) {
    run("vp", ["run", "--ignore-depends-on", task]);
  }
  prepareDocsDeployment(root);
  await prepareCloudflareBuildOutput(root);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await buildDocsForCloudflare();
}
