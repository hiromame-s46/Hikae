# 使用ライブラリと謝辞

Hikae の MIT ライセンスは各依存ライブラリのライセンスを変更しません。

| 用途 | プロジェクト |
| --- | --- |
| デスクトップ統合・ショートカット・自動起動 | [Tauri](https://github.com/tauri-apps/tauri) / [Plugins](https://github.com/tauri-apps/plugins-workspace) |
| UI | [Svelte](https://github.com/sveltejs/svelte) |
| 履歴・全文検索 | [rusqlite](https://github.com/rusqlite/rusqlite) / [SQLite](https://sqlite.org/copyright.html) |
| クリップボード・画像 | [clipboard-rs](https://crates.io/crates/clipboard-rs) / [image](https://crates.io/crates/image) |
| OS 連携 | [objc2](https://github.com/madsmtm/objc2) / [windows-rs](https://github.com/microsoft/windows-rs) / [Enigo](https://crates.io/crates/enigo) / [active-win-pos-rs](https://crates.io/crates/active-win-pos-rs) |
| ビルドとテスト | [Vite](https://github.com/vitejs/vite) / [Playwright](https://github.com/microsoft/playwright) |

各バージョンは [Cargo.lock](src-tauri/Cargo.lock) と [package-lock.json](package-lock.json) に記録しています。対象 OS ごとの依存関係は `cargo tree --locked --manifest-path src-tauri/Cargo.toml`、フロントエンドは `npm ls --all` で確認できます。
