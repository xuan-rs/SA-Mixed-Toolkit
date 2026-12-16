## About Repository

A toolkit for GTA SA, built with Rust + Tauri 2 (Vue, TypeScript)

## About Comments

- Use English for all code comments, EXCEPT the Chinese summary in file-level and function-level headers.
- For file and function headers: put the concise English description on the first line, followed by the Chinese summary/translation on the next line.
- Example header format:

```rust
// Parses the config and returns validation results
// 用于解析配置并返回校验结果
```

- Inline and block comments: English only.
- **Do not add `===` or `---`**.
- Code comments other than function headers and file headers should not indicate what they do, but rather what they can do or solve.
- Do not add extra periods at the end of comments.
- At the beginning of each function and file, label what the function or file does.

## About Building and Testing

- The folder used for testing must be placed in `SA-Mixed-Toolkit/tests` at the repository root, instead of in `SA-Mixed-Toolkit/src-tauri/tests` or other paths.
- Compile using `npm run tauri -- build --bundles nsis`.
  - Do not build MSI.
- For cross-platform / multi-system testing, use **GitHub Actions**.
- Use `cargo test` or `cargo test <test_name> -- --nocapture` for testing.
  - Also, you can add the file name and function name to be tested in the parameters of `cargo test`.
