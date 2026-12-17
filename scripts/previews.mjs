// 本番ビルドの WebView だけを操作する。見本データを使い、OS の履歴やキー登録には触れない。
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { chromium } from "playwright-core";

let browser;
before(async () => { browser = await chromium.launch({ headless: true }); });
after(async () => { await browser?.close(); });

function screen(name, suffix, run) {
  test(name, async () => {
    const settings = suffix.includes("#settings");
    const welcome = suffix.includes("#welcome");
    const viewport = settings ? { width: 774, height: 676 } : welcome ? { width: 594, height: 658 } : { width: 706, height: 440 };
    const p = await browser.newPage({ viewport, reducedMotion: "reduce", locale: "ja-JP" });
    p.setDefaultTimeout(4000);
    const errors = [];
    p.on("pageerror", error => errors.push(error.message));
    try {
      // サーバーを立てず、dist 内のファイルだけを返す。
      await p.route("**/*", async route => {
        const url = new URL(route.request().url());
        if (url.origin === "http://hikae.test" && (url.pathname === "/" || /^\/assets\/[\w.-]+$/.test(url.pathname))) {
          return route.fulfill({ path: "dist" + (url.pathname === "/" ? "/index.html" : url.pathname) });
        }
        return route.abort();
      });
      await p.goto("http://hikae.test/" + suffix);
      await p.locator(settings ? ".shell" : welcome ? "main" : ".frame.shown").waitFor();
      const output = () => p.evaluate(() => ({ text: window.__mockClipboard(), sent: window.__mockDeliveries() }));
      const key = name => p.keyboard.press(name);
      const row = i => p.locator(".row[data-index]").nth(i);
      const orders = () => p.locator(".batch ol li").count();
      const emit = token => p.evaluate(id => window.__mockEmit("quick-release", id), token);
      await run({ p, key, row, output, orders, emit });
      assert.deepEqual(errors, []);
    } finally {
      await p.close();
    }
  });
}

screen("panel","",async ({p})=>p.screenshot({path:"previews/panel.png"}));
screen("settings","#settings",async ({p})=>p.screenshot({path:"previews/settings.png"}));
