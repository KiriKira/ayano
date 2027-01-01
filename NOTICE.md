# 词典的来历和许可证

Ayano 的代码以 [GPL-3.0-or-later](LICENSE) 发布，不提供任何担保。链接了 Ayano 的程序，发布时也要遵守 GPL。

词典不在代码里，是彼此独立的数据文件，按各自的许可证分发。许可证全文见 [licenses/dictionaries.txt](licenses/dictionaries.txt)，怎么生成的见 [data/README.md](data/README.md)。

| 文件 | 许可证 | 来源 |
|---|---|---|
| `zh.bin` 简体中文 | GPL-3.0 | 雾凇拼音 rime-ice（GPL-3.0）；日本地名、店名、人名、作品名来自 Wikidata（CC0）；网络用语来自中文维基百科词条，经 fcitx5-pinyin-zhwiki（CC BY-SA 4.0） |
| `hant.bin` 繁体中文 | GPL-3.0 | 新酷音 libchewing-data（LGPL-2.1-or-later）、小麦注音 McBopomofo（MIT）、[CC-CEDICT](https://www.mdbg.net/chinese/dictionary?page=cc-cedict) 的繁体一栏（CC BY-SA 4.0）；词频来自台湾教育部国家教育研究院的通用词频表（[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)），经过换算；多音字比例来自 Rime 朙月拼音（LGPL-3.0），表情来自 rime-emoji（LGPL-3.0） |
| `moe.bin` 二次元词 | **CC BY-NC-SA 3.0 CN，仅限非商业使用** | 萌娘百科词条，经 fcitx5-pinyin-moegirl / mw2fcitx，转成了简体和 Ayano 的格式 |
| `jp.bin` 打中文出日文 | GPL-3.0 | 手工整理；Wikidata（CC0）的日中对照；读音来自 Mozc（BSD-3-Clause） |
| `ja.bin` 日语 | BSD-3-Clause 等 | Mozc 及其所含的 IPAdic、冲绳词典等数据 |
| `en.bin` 英语 | GPL-3.0 | Android Open Source Project（Apache-2.0）、rime-ice（GPL-3.0） |

词频统计用到的语料：LCCC、OpenSubtitles 2018、Zhihu-KOL、中文维基百科、萌娘百科等，完整名单见 [data/README.md](data/README.md)；繁体用了 PTT 回文（Gossiping-Chinese-Corpus）、DRCD（CC BY-SA 3.0）、台湾法规、台湾新闻（icorpus）。只取统计数字，不含原文。

要商业使用，不要带上 `moe.bin`。没有它引擎照常工作。
