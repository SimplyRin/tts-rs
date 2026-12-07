//! 日本語の読み上げ (Open JTalk) のための部品。
//!
//! - `text`: チャットのメッセージを、読み上げ用のテキストに整形する
//! - `voice`: ユーザー ID から、そのユーザーの声 (音声モデル・ピッチ・速さ) を決める
//! - `openjtalk`: `open_jtalk` コマンドで音声ファイル (wav) を生成する

pub mod openjtalk;
pub mod text;
pub mod voice;

pub use openjtalk::{OpenJTalk, OpenJTalkOptions};
pub use voice::TtsVoice;
