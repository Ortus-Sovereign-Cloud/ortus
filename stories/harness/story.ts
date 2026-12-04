// Story steps as tests. A story runs its steps in order on one fresh
// installation; each test is named after the step it proves, as in the
// design: "S2.1 Opens the admin console for the first time ...".
//
//   import { story, step } from "../harness/story.ts";
//   story("Story 2", () => {
//     step("S2.1", async ({ page, ortus }) => { ... });
//   });
import { test as base, expect } from "@playwright/test";
import steps from "../steps.json" with { type: "json" };
import { startOrtus, type Installation } from "./ortus.ts";

export interface Step {
  id: string;
  story: string;
  title: string;
  time: string;
  who: string;
  text: string;
  board: string;
  release: string;
  v1: boolean;
  v1_scope?: string;
}

export const STEPS: Step[] = steps as Step[];

export function findStep(id: string): Step {
  const found = STEPS.find((s) => s.id === id);
  if (!found) throw new Error(`there is no story step ${id} in steps.json`);
  return found;
}

/**
 * One installation for every step of a story file: fresh for each file,
 * even when one worker runs several files.
 */
/** At most this many loads (GET) of one API address by one browser within
 * LOOP_WINDOW ms; writes (typing saves as it goes) get WRITE_MAX. */
const LOOP_MAX = 12;
const WRITE_MAX = 40;
const LOOP_WINDOW = 10_000;

/**
 * API addresses the pages asked for more than LOOP_MAX times within
 * LOOP_WINDOW: a screen made again and again loads its data each time,
 * and the person sees one that never settles (a document from Drive once
 * reloaded 18 times in 10 s on the iPhone). Steps only look at the screen
 * when they check; this looks at every request in between.
 */
export function loops(seen: Map<string, number[]>): string[] {
  const found: string[] = [];
  for (const [key, times] of seen) {
    times.sort((a, b) => a - b);
    let start = 0;
    let most = 0;
    times.forEach((t, end) => {
      while (t - times[start]! >= LOOP_WINDOW) start++;
      most = Math.max(most, end - start + 1);
    });
    if (most > (key.includes(" GET ") ? LOOP_MAX : WRITE_MAX)) found.push(`${key} was asked for ${most} times within ${LOOP_WINDOW / 1000} s`);
  }
  return found;
}

export const test = base.extend<{ ortus: Installation; ortusEnv: Record<string, string>; noLoops: void }, { installations: Map<string, Promise<Installation>> }>({
  // Every page of the step, in the default context and in those it makes
  // for other people: no API address in a loop (see loops()).
  noLoops: [
    async ({ browser, context }, use) => {
      const seen = new Map<string, number[]>();
      // Per browser (each person's own): three people opening the same
      // screen are not one screen in a loop.
      let browsers = 0;
      const watch = (c: import("@playwright/test").BrowserContext) => {
        const who = `browser ${++browsers}:`;
        c.on("request", (r) => {
          const u = new URL(r.url());
          if (!u.pathname.startsWith("/api/")) return;
          const key = `${who} ${r.method()} ${u.pathname}`;
          const list = seen.get(key) ?? [];
          list.push(Date.now());
          seen.set(key, list);
        });
      };
      watch(context);
      const made = browser.newContext.bind(browser);
      browser.newContext = async (...a: Parameters<typeof made>) => {
        const c = await made(...a);
        watch(c);
        return c;
      };
      try {
        await use();
      } finally {
        browser.newContext = made;
      }
      const found = loops(seen);
      expect(found, "a screen loads its data in a loop").toEqual([]);
    },
    { auto: true },
  ],
  // More settings for the story's installation: test.use({ ortusEnv: {...} }).
  ortusEnv: [{}, { option: true }],
  installations: [
    // eslint-disable-next-line no-empty-pattern
    async ({}, use) => {
      const all = new Map<string, Promise<Installation>>();
      await use(all);
      for (const one of all.values()) await (await one).stop();
    },
    { scope: "worker" },
  ],
  ortus: async ({ installations, ortusEnv }, use, info) => {
    // Steps are declared in this file (see step()), so the spec file is
    // the first part of the title path, not info.file.
    const file = info.titlePath[0] ?? info.file;
    let started = installations.get(file);
    if (!started) {
      started = startOrtus(ortusEnv);
      installations.set(file, started);
    }
    const installation = await started;
    await use(installation);
    if (info.status !== info.expectedStatus) {
      await info.attach("ortus.log", { body: installation.log.join(""), contentType: "text/plain" });
    }
  },
  baseURL: async ({ ortus }, use) => use(ortus.url),
});

export { expect };

/** A story: its steps run in order and stop at the first failure. */
export function story(name: string, body: () => void): void {
  test.describe(name, () => {
    test.describe.configure({ mode: "serial" });
    body();
  });
}

/** The test for one story step, named by its id and text. */
export function step(id: string, body: Parameters<typeof test>[2]): void {
  const s = findStep(id);
  test(`${s.id} ${s.v1_scope ?? s.text}`, { tag: [`@${s.id}`, s.v1 ? "@v1" : "@later"] }, body);
}
