import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { version, releaseFiles, validateVersion, digests, releaseNotes } from "./beta.mjs";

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

test("release notes are written for this version", () => {
  const digest = "ab".repeat(32);
  const notes = releaseNotes(digest);
  assert.ok(notes.includes(`Kenrori-Localize-v${version}-windows-x64.zip`) && notes.includes(digest));
  assert.doesNotMatch(notes, /\{\w+\}/);
  const links = [...notes.matchAll(/\/blob\/([^/]+)\/([^)#]+)/g)];
  assert.ok(links.length > 3);
  for (const [, tag, file] of links) {
    assert.equal(tag, "v" + version);
    assert.ok(existsSync(file), file);
  }
  for (const wrong of [undefined, "", "abc", digest.toUpperCase()]) {
    assert.throws(() => releaseNotes(wrong));
  }
});

test("publication is tag-only and becomes the latest release", () => {
  const workflow = readFileSync(".github/workflows/beta.yml", "utf8");
  assert.match(workflow, /github\.ref_type == 'tag'/);
  assert.match(workflow, /--verify-tag/);
  // GitHub never shows a prerelease as the latest one.
  assert.match(workflow, /--latest /);
  assert.match(workflow, /--notes-file RELEASE-NOTES\.md/);
  assert.doesNotMatch(workflow, /pull_request_target|--clobber|--prerelease|--latest=false/);
  // The application only trusts a package that was built from its tag.
  assert.match(workflow, /if: github\.event_name == 'push' && github\.ref == 'refs\/heads\/main'/);
  assert.match(workflow, /gh workflow run beta\.yml --ref "\$tag"/);
});
