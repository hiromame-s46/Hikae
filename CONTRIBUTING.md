# 開発に参加する

不具合は [Issues](https://github.com/hiromame-s46/Hikae/issues/new/choose) へ、脆弱性は [非公開窓口](SECURITY.md) へお願いします。[行動規範](CODE_OF_CONDUCT.md)に沿って、架空のデータで再現してください。

## 手元で確認する

Node.js 24、Rust stable、macOS の Xcode Command Line Tools または Windows の MSVC C++ ビルドツールと WebView2 を用意します。

```sh
npm ci
npm run check
npm test
npm run build
npx playwright-core install chromium --only-shell
npm run test:ui
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

画面の確認には見本データを使う `npm run dev` を推奨します。ビルド後に `node scripts/previews.mjs` で README の画像を更新できます。ネイティブ動作は `npm run tauri dev -- --config src-tauri/tauri.dev.conf.json` で保存先を分けます。実際のクリップボードが記録されるため通常版を終了し、テスト用の内容だけを使ってください。

PR は変更の目的、再現手順、確認した環境と未検証の環境を記載してください。検索や変換の変更には回帰テストを追加し、画面変更には見本データの画像を添えてください。依存を変更する場合はロックファイルとライセンス表記も確認します。

## メンテナー向けリリース手順

1. package.json、package-lock.json、src-tauri の Cargo.toml、Cargo.lock、tauri.conf.json の版を揃え、CHANGELOG を更新します。
2. main のテストを確認し、対象コミットに vX.Y.Z 形式のタグを付けて push します。
3. Actions が 4 機種分のビルド後に下書きを作成します。失敗した場合は対象ジョブのログを確認し、公開済みタグを移動せず修正します。
4. SHA256SUMS.txt と各ファイルを照合し、各機種で新規導入・更新・終了・再起動・除外設定・貼り付けを確認します。署名、公証、未確認環境、既知の制限をリリース本文に明記して公開します。
