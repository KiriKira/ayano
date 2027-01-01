# 开发

## 测试

```bash
scripts/dict.py unpack
```

```bash
AYANO_DICT=$PWD/dict/bin cargo test --release
```

不设 `AYANO_DICT` 会跳过需要词典的测试。`tests/chaos.rs` 用随机操作压引擎，`ROUNDS=2000000` 可以跑久一点。

C 接口的例子也是测试，打几个词，核对结果：

```bash
cargo build --release -p ayano-capi
cc -Icrates/capi/include crates/capi/examples/type.c -Ltarget/release -layano_c -o target/type_c
mkdir -p target/user && LD_LIBRARY_PATH=target/release target/type_c dict/bin target/user
```

改了 `crates/capi/src/lib.rs`，头文件要一起改。已有的函数变了含义或参数，`AYANO_ABI` 加一。

## 准确率和速度

CI 用 `data/scripts/check_quality.py` 检查引擎有没有变差、变慢：首选和前五的准确率、边打边学时的首选准确率、选一次就排第一的比例都不能低于 `data/quality.json` 里的底线；每次按键的耗时和上一版在同一台机器上轮流跑，p50 不能慢 20%、p95 不能慢 25% 以上。准确率提高之后，用 `--write` 把底线提上去。其他评测方法见 [data/README.md](../data/README.md) 第 6 节。

## 更新词典

词典不进仓库，放在 Releases 里名为 `dict-数字` 的那一版，`dict/lock` 记着用哪一版和每个文件的 SHA-256。构建时按它下载和核对。

1. 照 [data/README.md](../data/README.md) 重新生成，得到一个有六个 `.bin` 的目录。
2. `scripts/dict.py pack 目录`：重新压缩变了的，`dict/lock` 里的版本号加一。
3. 提交 `dict/lock`。
4. `scripts/dict.py publish`：把文件推到临时分支 `publish/dict-数字`，工作流“词库”核对后发布，再删掉分支。发布好之前 CI 下载不到新词典。

旧版本不要删，旧的标签还要用它们。

## 发新版

把 `Cargo.toml` 里的版本号改好并合并，再到 Actions 运行“发布”。标签是 `v` 加版本号。

## 和文乃一起改

在文乃的 `native` 目录里用本地的引擎编译，不用先发布：

```bash
cargo build --release --config 'patch."https://github.com/KiriKira/ayano".ayano.path="/路径/ayano/crates/ayano"'
```
