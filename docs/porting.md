# 移植指南

把 Ayano 接到一个新平台上，要做三件事：把按键交给引擎，把候选画出来，把选中的字写进应用。下面用 C 接口的名字说明，Rust 里对应的是 `host::Host` 和 `session::Session`，多数方法去掉 `ayano_` 前缀就是。

## 一个按键的流程

```c
bool on_key(uint32_t c) {                       // 返回 true 表示这个键我们收下了
    if (is_digit(c) && ayano_is_composing(a) && scheme != AYANO_T9) ayano_select(a, c - '1');
    else if (c == ' ' && ayano_is_composing(a)) ayano_select(a, 0);
    else if (c == ENTER && ayano_is_composing(a)) ayano_commit_raw(a);
    else if (c == BACKSPACE) { if (!ayano_backspace(a)) { ayano_erased(a, 1); return false; } }
    else if (!ayano_key(a, c)) {                // 标点之类，引擎不收
        if (ayano_is_composing(a)) ayano_select(a, 0);
        insert(ayano_take_commit(a));
        ayano_committed_other(a);
        refresh();
        return false;
    }
    insert(ayano_take_commit(a));               // 可能是空的
    refresh();                                  // ayano_preedit、ayano_count、ayano_candidate
    return true;
}
```

- `ayano_select` 返回 `false` 表示只选定了前一部分，剩下的还在打，候选已经换成后面的了。
- 每次可能上屏的调用之后都取一次 `ayano_take_commit`。引擎内部出错时，打到一半的字母也从这里出来，不会丢。
- 没在打字时也可能有候选，那是联想的下一个词，照样显示、照样用 `ayano_select` 选。
- 按键耗时通常不到一毫秒，可以直接在处理按键的线程上调用。同一个引擎不能两个线程同时用。

## 要告诉引擎的事

| 什么时候 | 调用 |
|---|---|
| 换了输入框，或者光标被移走 | `ayano_reset`，然后把光标前的文字给 `ayano_set_context` |
| 标点、表情、粘贴的文字进了输入框 | `ayano_committed_other` |
| 用户在文字里退格 | `ayano_erased`，刚选错的词就不会被记住 |
| 密码框、隐私模式 | `ayano_configure`，`learn` 设为 `false` |
| 键盘收起 | `ayano_save_soon` 和 `ayano_rest` |
| 进程要退出 | `ayano_save` 或 `ayano_free` |

## 各种键盘

- **全拼、双拼**：传小写字母。全拼可以传 `'` 分隔音节，微软和搜狗双拼还用 `;`。
- **九宫格**：传 `2` 到 `9`。候选旁边的读音用 `ayano_syllable` 取，用户点了就调 `ayano_pick_syllable`。
- **注音**：传注音符号本身（`ㄅ` 是 U+3105）和声调 `ˊˇˋ˙`，键位由你排。
- **日文**：传罗马字或者平假名。
- **触屏**：用 `ayano_key_near`，把手指附近别的键和它们的代价一起传，误触能自动纠正。代价是 `-ln(落在这里时想按那个键的概率 / 想按 c 的概率)`。
- **滑动**：先用 `ayano_keys` 说明 26 个字母键的位置，坐标以键宽和行高为 1；手指移动时把整条轨迹传给 `ayano_glide`，抬起时调 `ayano_end_glide`。

## 词典

`scripts/dict.py unpack 目录` 得到六个文件：

| 文件 | 大小 | |
|---|---|---|
| `zh.bin` | 103 MB | 简体中文 |
| `hant.bin` | 17 MB | 繁体中文 |
| `ja.bin` | 34 MB | 日文。打中文时也用它把罗马字变成日文 |
| `en.bin` | 10 MB | 英文。中英混打也用它 |
| `moe.bin` | 3 MB | 二次元词，仅限非商业使用 |
| `jp.bin` | 2 MB | 打中文出日文的名字 |

只需要带用得上的语言，缺了别的照样能用。`ayano_load_all` 按正确的顺序载入目录里有的；自己用 `ayano_load` 的话，`moe` 和 `jp` 要在中文之前。

文件是映射进内存的，用到哪里读哪里，系统缺内存时可以随时收回。所以要以未压缩的普通文件放在磁盘上，运行时不要改动。更新词典时写成新文件再改名，不要覆盖正在用的。

安装包里可以带压缩的：Releases 里 `dict-数字` 那一版是 xz 分段，每段 26 MB，能几段同时解压，`index` 每行是名字、原始大小、每段大小、原始文件 SHA-256 的前 12 位。文乃在第一次启动时解压，做法见它的 [Dicts.kt](https://github.com/KiriKira/typemore/blob/main/app/src/main/kotlin/dev/typemore/ime/engine/Dicts.kt)。

学习记录放在 `ayano_new` 给的目录里，同一时间只能有一个引擎用它。引擎在那里还会写 `engine-errors.txt`：出错时只记源码位置，不记输入的内容。

## 平台

CI 在 Linux、macOS 和 Windows 上跑全部测试，并检查 Android、iOS 和 WebAssembly 能编译。WebAssembly 没有文件映射，词典要用 `Container::from_bytes` 从内存载入，只有 Rust 接口，还没有人实际用过。

目前只有 Android 版的[文乃](https://github.com/KiriKira/typemore)在真机上用。它没有走 C 接口，而是用 Rust 写了一层 JNI，见 [native/src/lib.rs](https://github.com/KiriKira/typemore/blob/main/native/src/lib.rs)。

## C 接口里还没有的

导入导出词库（`book`）、查看和修改学过的词（`book::learned`）、只留候选的前半段（`Session::keep`）、回到拼音中间修改（`Session::point`）、按用户的手势校准滑动（`glide::Habit`）。需要时用 Rust 接口，或者照 `crates/capi/src/lib.rs` 加一个函数。
