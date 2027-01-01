# Ayano

[文乃输入法（Typemore）](https://github.com/KiriKira/typemore)的引擎，用 Rust 写成，不依赖任何平台，可以拿去做别的系统上的输入法。

- **中文**：全拼、四种双拼、九宫格、注音；简体和繁体各有词典。整句解码，整句里可以夹英文，打中文名字能出日文（`tangjihede` → ドンキ）
- **日文**：罗马字和假名输入，整句变换
- **英文**：补全和更正
- **滑动输入**：中文和英文，一笔可以滑几个词
- **学习**：选过的词排到前面，选错马上删掉就不算；记录有备份，坏了能恢复
- **导入词库**：搜狗、Rime、Gboard、百度、QQ、微软等格式

引擎不联网，也不画界面。它收按键，给候选；键盘、候选窗和往应用里写字由你来做。

## 试一下

需要 Rust 和 Python 3.10 以上。

```bash
scripts/dict.py unpack
```

```bash
cargo run --release --example type -- dict/bin zh womenqukaihui_
```

第一条从 Releases 下载约 78 MB 词典，解压到 `dict/bin/`，共约 170 MB。第二条模拟打字，每按一个键打印一次候选，`_` 是空格，数字选候选。

## 用在你的输入法里

Rust：

```toml
[dependencies]
ayano = { git = "https://github.com/KiriKira/ayano", tag = "v0.1.0" }
```

```rust
use ayano::{host::Host, session::Lang};

let mut h = Host::new("学习记录放的目录".into());
h.load_all("dict/bin".as_ref());
h.set_lang(Lang::Zh);
for c in "nihao".chars() { h.run(false, |s| s.key(c, &[])); }
assert_eq!(h.run(None, |s| s.text(0)).as_deref(), Some("你好"));
```

C、C++、Swift、C# 等用 C 接口：`cargo build --release -p ayano-capi` 得到动态库和静态库 `ayano_c`，头文件是 [ayano.h](crates/capi/include/ayano.h)，例子是 [type.c](crates/capi/examples/type.c)。

按键怎么传、词典怎么带、什么时候保存，见[移植指南](docs/porting.md)。

## 目录

| 目录 | 内容 |
|---|---|
| `crates/ayano` | 引擎 |
| `crates/capi` | C 接口 |
| `crates/tools` | 生成词典、评测 |
| `data` | 词典的原始数据和脚本，见 [data/README.md](data/README.md) |
| `dict/lock` | 用的是哪一版词典 |
| `docs` | [移植指南](docs/porting.md)、[开发](docs/development.md)、[滑动输入的识别](docs/glide.md)、[优化清单](docs/roadmap.md) |

## 许可证

代码是 [GPL-3.0-or-later](LICENSE)，用了它的输入法也要以兼容 GPL 的许可证公开源码。词典各有许可证，其中二次元词库 `moe.bin` **仅限非商业使用**，可以不带，见 [NOTICE.md](NOTICE.md)。

设计上受 [Rime](https://rime.im/) 和 [Fcitx5](https://fcitx-im.org/) 启发。
