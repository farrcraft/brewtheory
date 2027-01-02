/**
 * The few WebDriver commands the smoke test needs. Node's `fetch` gives up after 5 minutes without an answer, and the first
 * session on iOS can take longer than that, so this uses `node:http` (PLAN-0004, T3 results).
 */
import http from "node:http";
import { setTimeout as sleep } from "node:timers/promises";
import type { Point } from "./page.ts";
import { APP_ID } from "./phone.ts";

const HOST = "127.0.0.1";
const NATIVE = "NATIVE_APP";
const WEB_VIEW_TIMEOUT_MS = 120_000;
/** The slowest is the first session on iOS. */
const REQUEST_TIMEOUT_MS = 600_000;

/** One request to Appium. Throws with Appium's message if it fails. */
async function request(port: number, method: string, path: string, body?: unknown): Promise<unknown> {
  const payload = body === undefined ? undefined : JSON.stringify(body);
  const { status, text } = await new Promise<{ status: number; text: string }>((resolve, reject) => {
    const headers = payload === undefined ? {} : { "content-type": "application/json" };
    const call = http.request({ host: HOST, port, method, path, agent: false, headers }, (response) => {
      const chunks: Buffer[] = [];
      response.on("data", (chunk: Buffer) => chunks.push(chunk));
      response.on("error", reject);
      response.on("end", () => {
        resolve({ status: response.statusCode ?? 0, text: Buffer.concat(chunks).toString("utf8") });
      });
    });
    call.setTimeout(REQUEST_TIMEOUT_MS, () => {
      call.destroy(new Error(`${method} ${path} got no answer`));
    });
    call.on("error", reject);
    call.end(payload);
  });
  const { value } = JSON.parse(text) as { value: unknown };
  if (status >= 400) {
    const { message = text } = (value ?? {}) as { message?: string };
    throw new Error(`${method} ${path} failed (${String(status)}): ${message.split("\n")[0] ?? ""}`);
  }
  return value;
}

/** Whether an Appium server answers on this port. */
export async function isReady(port: number): Promise<boolean> {
  try {
    await request(port, "GET", "/status");
    return true;
  } catch {
    return false;
  }
}

/**
 * The app's webview among Appium's contexts, or `undefined` while there is none. On Android its name has the app's id, and other
 * apps have webviews too. On iOS the names are numbers, and only the app is running.
 */
export function webViewOf(contexts: readonly string[], appId: string): string | undefined {
  return contexts.find((name) => name === `WEBVIEW_${appId}` || /^WEBVIEW_[\d.]+$/.test(name));
}

/** The script that calls a function of ours in the page. The function can't use anything outside it. */
export function pageScript(run: (...args: never[]) => unknown): string {
  return `return (${run.toString()}).apply(null, arguments);`;
}

/** An Appium session, which is in the app's webview or in the native app. It changes over when a command needs the other. */
export class Session {
  readonly #port: number;
  readonly #path: string;
  #inWebView = false;

  private constructor(port: number, id: string) {
    this.#port = port;
    this.#path = `/session/${id}`;
  }

  static async start(port: number, capabilities: Record<string, unknown>): Promise<Session> {
    const value = await request(port, "POST", "/session", { capabilities: { alwaysMatch: capabilities } });
    return new Session(port, (value as { sessionId: string }).sessionId);
  }

  #send(method: string, path: string, body?: unknown): Promise<unknown> {
    return request(this.#port, method, this.#path + path, body);
  }

  async #toWebView(): Promise<void> {
    if (this.#inWebView) return;
    const deadline = Date.now() + WEB_VIEW_TIMEOUT_MS;
    let problem = "Appium lists no webview";
    while (Date.now() < deadline) {
      try {
        const name = webViewOf((await this.#send("GET", "/contexts")) as string[], APP_ID);
        if (name !== undefined) {
          await this.#send("POST", "/context", { name });
          this.#inWebView = true;
          return;
        }
      } catch (error) {
        problem = String(error);
      }
      await sleep(1_000);
    }
    throw new Error(`no way into the app's webview: ${problem}`);
  }

  /** Leaves the webview. Needed before the app ends, and for native commands. */
  async toNative(): Promise<void> {
    if (!this.#inWebView) return;
    this.#inWebView = false;
    await this.#send("POST", "/context", { name: NATIVE });
  }

  /** Runs a function in the page, and returns what it returns. */
  async page<A extends unknown[], R>(run: (...args: A) => R, ...args: A): Promise<Awaited<R>> {
    await this.#toWebView();
    return (await this.#send("POST", "/execute/sync", { script: pageScript(run), args })) as Awaited<R>;
  }

  /** Runs one of Appium's own commands, such as `mobile: tap`. */
  async native(script: string, options: Record<string, unknown> = {}): Promise<unknown> {
    await this.toNative();
    return this.#send("POST", "/execute/sync", { script, args: [options] });
  }

  /** Presses a native element, found by XPath. */
  async press(xpath: string): Promise<void> {
    await this.toNative();
    const element = (await this.#send("POST", "/element", { using: "xpath", value: xpath })) as Record<string, string>;
    await this.#send("POST", `/element/${Object.values(element)[0] ?? ""}/click`, {});
  }

  /** The top left corner of a native element, found by XPath, in the screen's own pixels. */
  async corner(xpath: string): Promise<Point> {
    await this.toNative();
    const element = (await this.#send("POST", "/element", { using: "xpath", value: xpath })) as Record<string, string>;
    return (await this.#send("GET", `/element/${Object.values(element)[0] ?? ""}/rect`)) as Point;
  }

  /** The app's native elements, as XML. */
  async source(): Promise<string> {
    await this.toNative();
    return (await this.#send("GET", "/source")) as string;
  }

  async end(): Promise<void> {
    await this.#send("DELETE", "");
  }
}
