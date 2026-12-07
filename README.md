# tts-rs
[Open JTalk](https://open-jtalk.sp.nitech.ac.jp/) で日本語を読み上げるための Rust ライブラリです。Discord Bot などのチャットの読み上げ用です。

`open_jtalk` コマンド、辞書、音声モデル (`.htsvoice`) は別に用意してください。

```toml
[dependencies]
tts-rs = { git = "https://github.com/SimplyRin/tts-rs" }
```

```rust
use tts_rs::{text, OpenJTalk, OpenJTalkOptions, TtsVoice};

let jtalk = OpenJTalk::new(OpenJTalkOptions::default());
if jtalk.is_ready().await {
    if let Some(speech) = text::normalize("こんにちは https://example.com") {
        let voice = TtsVoice::for_user(123456789, jtalk.voices()).unwrap();
        jtalk.synthesize(&speech, &voice, std::path::Path::new("out.wav")).await;
    }
}
```

## License
[MIT License](LICENSE.md)
