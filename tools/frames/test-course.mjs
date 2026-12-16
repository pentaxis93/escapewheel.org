import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";

const draft = "invented-journal-words-moonlit-larch";
const stale = "invented-stale-words-silver-bridge";
const lesson = "invented-lesson-guidance-apple-river";
const purchase = "00000000-0000-0000-0000-000000000070";

async function searchFiles(directory, markers) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      await searchFiles(path, markers);
    } else if (entry.isFile()) {
      const bytes = await readFile(path);
      assert(!markers.some(marker => bytes.includes(marker)), `private fixture marker in ${entry.name}`);
    }
  }
}

export async function testCourse(browser, root, check, timeout) {
  const child = spawn("sh", ["tools/test/course-db.sh", "--fixture"], { cwd: root });
  child.stdin.on("error", error => { if (error.code !== "EPIPE") child.kill(); });
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const exited = once(child, "exit");
  const logs = [];
  child.stderr.setEncoding("utf8");
  child.stderr.on("data", line => logs.push(line));
  const contexts = [];
  const codes = [];
  const traffic = [];
  const controls = [];
  const next = async () => {
    let timer;
    try {
      const line = await Promise.race([
        lines.next(),
        exited.then(() => ({ done: true })),
        new Promise((_, reject) => {
          timer = setTimeout(() => reject(new Error("the course fixture stopped responding")), timeout);
        }),
      ]);
      assert(!line.done, "the course fixture exited before answering");
      return line.value;
    } finally {
      clearTimeout(timer);
    }
  };
  const command = async line => {
    controls.push(line);
    child.stdin.write(`${line}\n`);
    return next();
  };
  let closed = false;
  try {
    const ready = await next();
    const origin = ready.match(/^ready (http:\/\/127\.0\.0\.1:\d+)$/)?.[1];
    assert(origin, "the course fixture must report a loopback listening address");
    const open = async (viewport, javaScriptEnabled = true) => {
      const context = await browser.newContext({ viewport, javaScriptEnabled });
      contexts.push(context);
      context.on("request", request => traffic.push(`${request.method()} ${request.url()}`));
      return context;
    };
    const signIn = async (context, who) => {
      const page = await context.newPage();
      const response = await page.goto(`${origin}/course/sign-in/`);
      assert.equal(response.status(), 200, "the sign-in form is available");
      await page.getByLabel("Email address").fill(`${who}-reader@example.invalid`);
      await page.getByRole("button", { name: "Send code" }).click();
      const code = (await command(`code ${who}`)).match(/^code (\d{8})$/)?.[1];
      assert(code, "the invented mailbox did not receive a code");
      codes.push(code);
      await page.getByLabel("Code", { exact: true }).fill(code);
      await page.getByRole("button", { name: "Sign in" }).click();
      await page.waitForURL(`${origin}/course/`, { timeout });
      return page;
    };
    const begin = async page => {
      await page.getByLabel("Time zone").selectOption("UTC");
      const button = page.getByRole("button", { name: "Begin" });
      await button.focus();
      await button.press("Enter");
      await page.getByRole("link", { name: "Lesson 1", exact: true }).waitFor({ timeout });
    };
    const first = await open({ width: 360, height: 800 });
    const denied = await first.newPage();
    await denied.goto(`${origin}/course/lessons/1/`);
    assert.equal(denied.url(), `${origin}/course/sign-in/`, "a signed-out reader cannot open a lesson");
    await denied.close();
    const reader = await signIn(first, "first");
    const account = await first.newPage();
    await account.goto(`${origin}/account/`);
    assert.equal(await account.getByRole("link", { name: "Your place" }).getAttribute("href"), "/course/");
    assert.equal(await account.getByLabel("New email address").count(), 1);
    await account.close();
    await begin(reader);
    await reader.getByRole("link", { name: "Lesson 1", exact: true }).click();
    await reader.getByRole("button", { name: "Mark complete" }).click();
    await reader.getByText("Completed lessons: 1", { exact: true }).waitFor({ timeout });
    assert.equal(await reader.getByRole("button", { name: "Open next lesson" }).count(), 0);
    const polled = reader.waitForResponse(response => response.url() === `${origin}/progress/`, { timeout });
    const beforeFocus = traffic.length;
    await reader.evaluate(() => window.dispatchEvent(new Event("focus")));
    await polled;
    check(!traffic.slice(beforeFocus).includes(`GET ${origin}/course/`), "course focus refreshes progress without reading the index again");

    const countFetch = reader.waitForRequest(request => request.url() === `${origin}/counts/pages.json`, { timeout });
    await reader.getByRole("link", { name: "Lesson 1", exact: true }).click();
    const countHeaders = await (await countFetch).allHeaders();
    await reader.waitForFunction(() => document.documentElement.dataset.count === "set", null, { timeout });
    const count = reader.locator("a.count");
    check(await count.textContent() === "Witnesses 3" &&
      await count.getAttribute("href") === "https://escapewheel.org/statistics/#page-course-lessons-1" &&
      !countHeaders.cookie && !countHeaders.referer,
    "a lesson counts on its own origin without a cookie or referrer and links to the public Statistics row");
    await reader.locator("video").evaluate(video => { void video.play().catch(() => undefined); });
    await reader.waitForFunction(() => document.querySelector("video").error, null, { timeout });
    check(await reader.getByRole("heading", { name: "Demonstration as text" }).count() === 1 &&
      await reader.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
    "a narrow course lesson fits the screen and keeps equivalent text when the movie fails");
    const deniedRead = path => reader.evaluate(async path => {
      const response = await fetch(path, { redirect: "manual" });
      return { status: response.status, text: await response.text() };
    }, path);
    const unreachable = await deniedRead("/course/lessons/01/");
    const unreleased = await deniedRead("/course/lessons/99/");
    check(unreachable.status === 404 && unreleased.status === 404, "noncanonical and unreleased course readings return 404");

    const sameOwner = await first.newPage();
    await sameOwner.route("**/counts/pages.json", route => route.abort());
    await sameOwner.goto(`${origin}/course/`);
    check(await sameOwner.getByText("Completed lessons: 1", { exact: true }).count() === 1,
      "a new tab resumes the same completed lesson");
    await sameOwner.waitForFunction(() => document.documentElement.dataset.count === "none", null, { timeout });
    check(await sameOwner.locator("a.count").textContent() === "Witnesses", "the course index keeps its public link when counts are unavailable");
    await sameOwner.goto(`${origin}/journal/1/`);
    await reader.addInitScript(() => {
      const now = Date.now.bind(Date);
      Date.now = () => now() + 3_600_000;
    });
    await reader.getByRole("link", { name: "Open your journal" }).click();
    assert.equal(await command("pass twenty minutes"), "ok");
    await reader.getByLabel("Your words").fill(draft);
    await reader.getByRole("button", { name: "Save", exact: true }).click();
    await reader.getByText("Saved.", { exact: true }).waitFor({ timeout });
    check(Number(await reader.locator("#journal-private").getAttribute("data-expires-after")) >= 29 * 60_000,
      "an explicit save renews idle time on a browser with a fast clock");
    await sameOwner.getByLabel("Your words").fill(stale);
    await sameOwner.getByRole("button", { name: "Save", exact: true }).click();
    await sameOwner.getByRole("heading", { name: "Currently saved" }).waitFor({ timeout });
    check(await sameOwner.locator("pre").textContent() === draft &&
      await sameOwner.getByLabel("Words to reconcile").inputValue() === stale,
    "a stale tab shows both versions to the same owner without replacing the saved words");

    const other = await open({ width: 1100, height: 900 }, false);
    const second = await signIn(other, "second");
    await begin(second);
    await second.getByRole("link", { name: "Lesson 1", exact: true }).click();
    assert.equal(await command("try damaged edition"), "unchanged");
    await second.reload();
    check(await second.getByRole("heading", { name: "Demonstration as text" }).count() === 1 &&
      await sameOwner.locator("pre").textContent() === draft,
    "a failed edition leaves released reading and the first owner's saved words available");
    check(await second.locator("a.count").textContent() === "Witnesses", "Witnesses remains a link without scripts");
    await second.getByRole("link", { name: "Open your journal" }).click();
    check(await second.getByLabel("Your words").inputValue() === "", "a second reader cannot see the first owner's words");
    await second.getByLabel("Your words").fill("Invented writing from a second reader.");
    await second.getByRole("button", { name: "Save", exact: true }).click();
    check(await second.getByText("Saved.", { exact: true }).count() === 1, "the desktop journal form saves without script");

    const history = await first.newPage();
    await history.goto(`${origin}/course/`);
    await history.goto(`${origin}/journal/1/`);
    await history.getByRole("button", { name: "Sign out" }).click();
    await history.waitForURL(`${origin}/course/sign-in/`, { timeout });
    await history.goBack();
    check(!(await history.content()).includes(draft), "history after sign-out reveals no journal words");
    await reader.evaluate(() => window.dispatchEvent(new Event("focus")));
    await reader.waitForFunction(() => !document.querySelector("#journal-body"), null, { timeout });
    check(!(await reader.content()).includes(draft), "an open writing page clears private text after session loss");

    assert.equal(await command("next day"), "ok");
    const tomorrow = await signIn(first, "first");
    await tomorrow.getByRole("button", { name: "Open next lesson" }).click();
    await tomorrow.getByRole("link", { name: "Lesson 2", exact: true }).waitFor({ timeout });
    check(true, "the returning member can open the successor once the local date advances");

    await tomorrow.goto(`${origin}/account/`);
    await tomorrow.getByLabel("New email address").fill("changed-reader@example.invalid");
    await tomorrow.getByRole("button", { name: "Send both confirmation codes" }).click();
    const oldCode = (await command("code first")).match(/^code (\d{8})$/)?.[1];
    const newCode = (await command("code changed")).match(/^code (\d{8})$/)?.[1];
    assert(oldCode && newCode, "a mailbox change must confirm both mailboxes");
    codes.push(oldCode, newCode);
    await tomorrow.getByLabel("Code from the current address").fill(oldCode);
    await tomorrow.getByLabel("Code from the new address").fill(newCode);
    await tomorrow.getByRole("button", { name: "Change login email" }).click();
    await tomorrow.waitForURL(`${origin}/course/sign-in/`, { timeout });
    const changed = await signIn(first, "changed");
    check(await changed.getByRole("link", { name: "Lesson 2", exact: true }).count() === 1,
      "a member can change their login mailbox and resume the same course place");

    const missing = await changed.evaluate(async paths => Promise.all(paths.map(async path => {
      const response = await fetch(path, { redirect: "manual" });
      return { status: response.status, text: await response.text() };
    })), ["/course/fixture", "/editions/", "/inventory.json", "/course/lessons/1/inventory.json"]);
    check(missing.every(response => response.status === 404),
      "the course router exposes no fixture or edition browsing endpoint to a member");
    for (const body of [unreachable.text, unreleased.text, ...missing.map(response => response.text)]) {
      assert(![draft, stale, lesson, purchase, ...codes].some(marker => body.includes(marker)));
    }
    await Promise.all(contexts.map(context => context.close()));
    closed = true;
    child.stdin.end("stop\n");
    const [exitCode] = await exited;
    assert.equal(exitCode, 0, "the course fixture and its disposable database must stop cleanly");
    const privateMarkers = [draft, stale, lesson, purchase, ...codes];
    assert(!privateMarkers.some(marker => logs.join("").includes(marker)), "private fixture marker in service logs");
    assert(!privateMarkers.some(marker => traffic.join("\n").includes(marker)), "private fixture marker in request trace");
    assert(!privateMarkers.some(marker => controls.join("\n").includes(marker)), "private fixture marker in control requests");
    await searchFiles(join(root, "target/check-a"), privateMarkers);
    check(true, "private fixture markers stay out of public artifacts, requests, errors, and service logs");
  } finally {
    if (!closed) await Promise.all(contexts.map(context => context.close()));
    if (!child.stdin.destroyed && !child.stdin.writableEnded) child.stdin.end("stop\n");
    await exited;
  }
}
