import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { version, releaseFiles, validateVersion, digests } from "./beta.mjs";

test("desktop, Patcher and release tag agree", () => {
  assert.match(version, /^\d+\.\d+\.\d+-beta\.[1-9]\d*$/);
  validateVersion("v" + version);
  for (const wrong of ["main", "v0.3.1", "v0.4.0-beta.0", "v" + version + "x"]) {
    assert.throws(() => validateVersion(wrong));
  }
});

test("portable ZIP accepts only the two programs, guide and notices", () => {
  assert.deepEqual(releaseFiles, [
    "kenrori-localize.exe", "kenrori-localize-patcher.exe",
    "HUONG-DAN.txt", "THIRD-PARTY.txt",
  ]);
  const input = new Map([["kenrori-localize.exe", Buffer.from("abc")]]);
  assert.equal(digests(input), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  kenrori-localize.exe\n");
  input.set("patch.json", Buffer.from("{}"));
  assert.throws(() => digests(input));
});

test("publication is tag-only with prerelease and stable guards", () => {
  const workflow = readFileSync(".github/workflows/beta.yml", "utf8");
  assert.match(workflow, /github\.ref_type == 'tag'/);
  assert.match(workflow, /--verify-tag/);
  assert.match(workflow, /--prerelease/);
  assert.match(workflow, /--latest=false/);
  assert.doesNotMatch(workflow, /pull_request_target|--clobber/);
});
