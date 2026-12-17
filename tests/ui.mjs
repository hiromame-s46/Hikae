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

for (const [platform, mod] of [["macos", "Meta"], ["windows", "Control"]]) {
  const panel = (name, run, extra = "") => screen(platform + " / " + name, "?platform=" + platform + extra, run);
  // macOS で物理 Ctrl + クリックを送るとコンテキストメニューになるため Windows の DOM イベントを再現。
  const pick = row => mod === "Meta" ? row.click({ modifiers: [mod] }) : row.dispatchEvent("click", { ctrlKey: true, button: 0 });

  panel("V を離しても継続し、修飾キーの解放で 1 回だけ貼る", async ({ p, key, output, emit }) => {
    await p.keyboard.down(mod);
    await key("v");
    await p.keyboard.down("v");
    await p.keyboard.down("v"); // リピート
    await p.keyboard.up("v");
    assert.deepEqual((await output()).sent, []);
    await p.keyboard.up(mod);
    await emit(1);
    assert.deepEqual(await output(), { text: "#4B47C9", sent: ["keystroke"] });
  });
  panel("長押しは先頭から開始し、前の解放通知は無視", async ({ emit, output }) => {
    await emit(3);
    assert.equal((await output()).text, "");
    await emit(1);
    assert.match((await output()).text, /^明日の定例/);
  }, "&quick");
  panel("呼び出しキーを押したまま再度押すと次へ進み、修飾キーを離すと貼る", async ({ p, output, emit }) => {
    const cycle = () => p.evaluate(() => window.__mockEmit("panel-cycle", 1));
    // 開いただけで離しても貼らない（従来どおり一覧を見るだけ）
    await emit(1);
    assert.deepEqual((await output()).sent, []);
    await cycle();
    await cycle();
    await cycle(); // 古いセッションの合図は無視
    await p.evaluate(() => window.__mockEmit("panel-cycle", 9));
    assert.equal(await p.locator(".row.selected").getAttribute("data-index"), "3");
    const bar = await p.locator(".bar.cycling").textContent();
    assert.match(bar, mod === "Meta" ? /V で次へ.*⌘ を離して/ : /V で次へ.*Ctrl を離して/);
    await emit(1);
    assert.equal((await output()).sent.length, 1);
    assert.equal(await p.locator(".bar.cycling").count(), 0);
  });
  panel("Esc で中止", async ({ p, key, output }) => {
    await p.keyboard.down(mod);
    await key("v");
    await key("Escape");
    await p.keyboard.up(mod);
    assert.deepEqual((await output()).sent, []);
    assert.equal(await p.locator(".frame.shown").count(), 0);
  });
  panel("フォーカスを失ったら確定しない", async ({ p, output, emit }) => {
    await p.evaluate(() => window.dispatchEvent(new Event("blur")));
    await emit(1);
    assert.deepEqual((await output()).sent, []);
  }, "&quick");
  panel("範囲を拡縮し、逆順とタブ区切りでコピー", async ({ p, key, orders, output }) => {
    await key("Shift+ArrowDown");
    await key("Shift+ArrowDown");
    await key("Shift+ArrowUp");
    assert.equal(await orders(), 2);
    await p.getByRole("button", { name: "逆順" }).click();
    await p.getByText("タブ", { exact: true }).click();
    await key(mod + "+Enter");
    const { text, sent } = await output();
    assert.match(text, /^https:.*\t明日の定例.*\n差し替え/);
    assert.deepEqual(sent, ["copy"]);
  });
  panel("クリックで選んだ順から並べ替え・解除", async ({ p, row, key, orders, output }) => {
    for (const i of [2, 0, 1]) await pick(row(i));
    assert.equal(await orders(), 3);
    await p.getByRole("button", { name: "3 件目を上へ" }).click();
    await p.getByRole("button", { name: "3 件目を外す" }).click();
    await p.getByText("空行", { exact: true }).click();
    await key("Enter");
    assert.match((await output()).text, /^#4B47C9\n\nhttps/);
  });
  panel("検索とタブをまたいでテキストと画像を選ぶ", async ({ p, row, key, output }) => {
    await pick(row(2));
    const search = p.getByRole("combobox");
    await search.fill("ぎじろく");
    await p.locator(".row[data-index='0']#row-12").click();
    await search.fill("");
    await p.getByRole("tab", { name: "画像" }).click();
    await p.locator("#row-4").click();
    assert.match(await p.locator(".mixed").innerText(), /HTML/);
    await key("Enter");
    assert.match((await output()).text, /^#4B47C9\n議事録[\s\S]*\n\[画像\]$/);
  });
  panel("アクションの Enter では選択まで。本文は貼り付けない", async ({ p, key, orders, output }) => {
    await key(mod + "+k");
    await p.getByPlaceholder("操作を検索").fill("まとめて");
    await key("Enter");
    assert.equal(await orders(), 1);
    assert.deepEqual((await output()).sent, []);
  });
  panel("IME 変換中の Enter と編集欄の V は対象外", async ({ p, key, output }) => {
    await p.evaluate(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", isComposing: true })));
    await key(mod + "+e");
    await p.locator(".editor textarea").dispatchEvent("keydown", { key: "v", code: "KeyV", metaKey: true, ctrlKey: true });
    assert.deepEqual((await output()).sent, []);
    assert.equal(await p.locator(".frame.quick").count(), 0);
  });
  panel("ショートカット入力では貼り付け用キーを予約", async ({ p, key }) => {
    const field = p.getByRole("button", { name: "履歴を開くキーを変更" });
    await field.click();
    await key(mod + "+v");
    assert.match(await p.getByRole("alert").innerText(), /通常の貼り付けキー/);
    await field.click();
    await key(mod + "+Shift+b");
    assert.match(await field.innerText(), /B/);
    await p.getByText("片手で選ぶ", { exact: true }).click();
    await p.getByRole("switch").click();
    assert.equal(await p.getByRole("switch").getAttribute("aria-checked"), "true");
  }, "#settings");
}

screen("空の履歴で解放した場合は閉じるだけ", "?empty&quick", async ({ p, emit, output }) => {
  await emit(1);
  assert.equal(await p.locator(".frame.shown").count(), 0);
  assert.deepEqual((await output()).sent, []);
});
screen("消えた項目があれば部分的に貼り付けず選択を維持", "?missing", async ({ p, key, orders, output }) => {
  await key("Shift+ArrowDown");
  await key("Enter");
  assert.match(await p.locator(".toast").innerText(), /選び直してください/);
  assert.deepEqual((await output()).sent, []);
  assert.equal(await orders(), 2);
  await key("Escape");
  assert.equal(await orders(), 0);
});
screen("下端では下から上へ選択", "?flow=up", async ({ key, row, orders }) => {
  assert.equal((await row(0).boundingBox()).y + 16, 400);
  await key("Shift+ArrowUp");
  assert.equal(await orders(), 2);
});
screen("上端では検索欄を下にし、文字行の中央を開いた直後から合わせる", "?flow=headerBelow", async ({ row }) => {
  assert.equal((await row(0).boundingBox()).y + 16, 40);
});
screen("上端では検索欄を下にし、画像行の中央を合わせる", "?flow=headerBelow&images", async ({ p, row, key }) => {
  assert.equal((await row(0).boundingBox()).y + 26, 50);
  await p.getByRole("tab", { name: "画像" }).click();
  await p.locator("#row-4[data-index='1']").waitFor();
  await key("Shift+ArrowDown");
  const direction = p.getByText("横に並べる", { exact: true });
  await direction.click();
  assert.equal(await direction.getAttribute("aria-pressed"), "true");
});
screen("デモの早送り・巻き戻しと動きを減らす設定", "?new#welcome", async ({ p }) => {
  await p.getByText("まとめて貼る", { exact: true }).click();
  assert.equal(await p.getByRole("button", { name: "再生", exact: true }).count(), 1);
  const slider = p.getByRole("slider");
  await slider.fill("1000");
  assert.equal((await p.locator(".written").textContent()).split("\n").length, 3);
  await slider.fill("610");
  assert.equal(await p.locator(".scene .item").count(), 3);
});
screen("練習とやり直しで実際の履歴に書き込まない", "?step=try#welcome", async ({ p, key, output }) => {
  for (const n of [3, 2]) {
    for (let i = 1; i < n; i++) await key("Shift+ArrowDown");
    await key("Enter");
    assert.equal((await p.locator(".exercise .lines").textContent()).split("\n").length, n);
    await p.getByRole("button", { name: "もう一度" }).click();
  }
  assert.deepEqual(await output(), { text: "", sent: [] });
});
