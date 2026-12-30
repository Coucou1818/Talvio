//! Official Telegram TinyASR catalog metadata (flagship ZH+EN bilingual bundle
//! plus all 38 Hugging Face language packs and shared VAD/LID/TinyPar assets).

use crate::managers::model::{EngineType, ModelInfo};
use std::path::{Path, PathBuf};

/// Subdirectory inside `<models_dir>` holding all decompressed TinyASR files.
pub const TINYASR_SUBDIR: &str = "tinyasr";

/// Flagship bilingual Chinese + English auto-detect model id.
pub const TINYASR_AUTO_ZH_EN_ID: &str = "tinyasr-auto-zh-en";

/// Lightweight marker file stored inside `<models_dir>/tinyasr/` for the
/// bilingual bundle so `ModelManager::get_model_path` resolves cleanly.
pub const TINYASR_AUTO_ZH_EN_FILENAME: &str = "tinyasr/auto-zh-en.pack";

/// Shared helper file fetched once from Hugging Face and reused across all
/// TinyASR packs (`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).
#[derive(Debug, Clone, Copy)]
pub struct TinyAsrAsset {
    pub filename: &'static str,
    pub gz_url: &'static str,
    pub sha256: &'static str,
    pub gz_size_bytes: u64,
}

pub const ASSET_VAD: TinyAsrAsset = TinyAsrAsset {
    filename: "silero_vad.onnx",
    gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/silero_vad.onnx.gz",
    sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    gz_size_bytes: 1936861,
};

pub const ASSET_LID: TinyAsrAsset = TinyAsrAsset {
    filename: "tinylid.bin",
    gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tinylid.bin.gz",
    sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
    gz_size_bytes: 3877996,
};

pub const ASSET_PARA: TinyAsrAsset = TinyAsrAsset {
    filename: "tinypar.tpar",
    gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tinypar.tpar.gz",
    sha256: "cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50",
    gz_size_bytes: 714826,
};

pub const SHARED_ASSETS: &[TinyAsrAsset] = &[ASSET_VAD, ASSET_LID, ASSET_PARA];

/// Catalog metadata for one official Telegram TinyASR `.tzf` language pack.
#[derive(Debug, Clone, Copy)]
pub struct TinyAsrPackSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub tzf_filename: &'static str,
    pub gz_url: &'static str,
    pub sha256: &'static str,
    pub gz_size_bytes: u64,
    pub ui_languages: &'static [&'static str],
    pub supports_language_detection: bool,
}

/// All 38 official language packs published under `TelegramMessenger/TinyASR`.
pub const TINYASR_PACKS: &[TinyAsrPackSpec] = &[
    TinyAsrPackSpec {
        id: "tinyasr-zh",
        name: "TinyASR Chinese (Simplified, Traditional)",
        description: "Telegram TinyASR INT4 pack for Mandarin Chinese (Simplified & Traditional) with inline English code-switching.",
        tzf_filename: "zh.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/zh.tzf.gz",
        sha256: "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59",
        gz_size_bytes: 37248428,
        ui_languages: &["zh-Hans", "zh-Hant"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-en-ru-uk",
        name: "TinyASR English, Russian, Ukrainian",
        description: "Telegram TinyASR INT4 pack for English, Russian, and Ukrainian with automatic language detection.",
        tzf_filename: "en-ru-uk.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-ru-uk.tzf.gz",
        sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
        gz_size_bytes: 33400935,
        ui_languages: &["en", "ru", "uk"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-en-es-it-pt",
        name: "TinyASR Spanish, Italian, Portuguese",
        description: "Telegram TinyASR INT4 pack for Spanish, Italian, and Portuguese with inline English support.",
        tzf_filename: "en-es-it-pt.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-es-it-pt.tzf.gz",
        sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        gz_size_bytes: 32201841,
        ui_languages: &["es", "it", "pt"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-fr-de",
        name: "TinyASR French, German",
        description: "Telegram TinyASR INT4 pack for French and German with inline English words and brands.",
        tzf_filename: "fr-de.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fr-de.tzf.gz",
        sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
        gz_size_bytes: 32274593,
        ui_languages: &["fr", "de"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ja",
        name: "TinyASR Japanese",
        description: "Telegram TinyASR INT4 pack for Japanese (Standard, Hiragana, Katakana) with inline English.",
        tzf_filename: "ja.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ja.tzf.gz",
        sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
        gz_size_bytes: 38764152,
        ui_languages: &["ja"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ko",
        name: "TinyASR Korean",
        description: "Telegram TinyASR INT4 pack for Korean (Hangul) with inline English tech terms and number formatting.",
        tzf_filename: "ko.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ko.tzf.gz",
        sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
        gz_size_bytes: 37771646,
        ui_languages: &["ko"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-yue",
        name: "TinyASR Cantonese",
        description: "Telegram TinyASR INT4 pack for Cantonese (colloquial & formal) with inline English.",
        tzf_filename: "yue.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/yue.tzf.gz",
        sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
        gz_size_bytes: 39728127,
        ui_languages: &["yue"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-vi",
        name: "TinyASR Vietnamese",
        description: "Telegram TinyASR INT4 pack for Vietnamese with full diacritics and inline English.",
        tzf_filename: "vi.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/vi.tzf.gz",
        sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe",
        gz_size_bytes: 36794068,
        ui_languages: &["vi"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ar",
        name: "TinyASR Arabic",
        description: "Telegram TinyASR INT4 pack for Modern Standard Arabic and 11 regional dialects.",
        tzf_filename: "ar.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ar.tzf.gz",
        sha256: "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3",
        gz_size_bytes: 31288180,
        ui_languages: &["ar"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-id-ms",
        name: "TinyASR Indonesian, Malay",
        description: "Telegram TinyASR INT4 pack for Indonesian and Malay with automatic language detection.",
        tzf_filename: "id-ms.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/id-ms.tzf.gz",
        sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac",
        gz_size_bytes: 31307736,
        ui_languages: &["id", "ms"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-tr-az",
        name: "TinyASR Turkish, Azerbaijani",
        description: "Telegram TinyASR INT4 pack for Turkish and Azerbaijani with per-language orthography.",
        tzf_filename: "tr-az.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tr-az.tzf.gz",
        sha256: "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78",
        gz_size_bytes: 31313496,
        ui_languages: &["tr", "az"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-hi-mr-ur",
        name: "TinyASR Hindi, Marathi, Urdu",
        description: "Telegram TinyASR INT4 pack for Hindi, Marathi, and Urdu with inline English.",
        tzf_filename: "hi-mr-ur.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/hi-mr-ur.tzf.gz",
        sha256: "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed",
        gz_size_bytes: 31845582,
        ui_languages: &["hi", "mr", "ur"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-pl-cs-sk",
        name: "TinyASR Polish, Czech, Slovak",
        description: "Telegram TinyASR INT4 pack for Polish, Czech, and Slovak with Central European punctuation.",
        tzf_filename: "pl-cs-sk.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/pl-cs-sk.tzf.gz",
        sha256: "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd",
        gz_size_bytes: 31813763,
        ui_languages: &["pl", "cs", "sk"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-bg-sr-hr-bs-sl-mk",
        name: "TinyASR South Slavic (BG/SR/HR/BS/SL/MK)",
        description: "Telegram TinyASR INT4 pack for Bulgarian, Serbian, Croatian, Bosnian, Slovenian, and Macedonian.",
        tzf_filename: "bg-sr-hr-bs-sl-mk.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/bg-sr-hr-bs-sl-mk.tzf.gz",
        sha256: "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189",
        gz_size_bytes: 36792910,
        ui_languages: &["bg", "sr", "hr", "bs", "sl", "mk"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-nl-sv-no-da-is-af",
        name: "TinyASR Germanic (NL/SV/NO/DA/IS/AF)",
        description: "Telegram TinyASR INT4 pack for Dutch, Swedish, Norwegian (Bokmål & Nynorsk), Danish, Icelandic, and Afrikaans.",
        tzf_filename: "nl-sv-no-da-is-af.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/nl-sv-no-da-is-af.tzf.gz",
        sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
        gz_size_bytes: 38278216,
        ui_languages: &["nl", "sv", "no", "nn", "da", "is", "af"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-he",
        name: "TinyASR Hebrew",
        description: "Telegram TinyASR INT4 pack for Modern Hebrew with inline English and number formatting.",
        tzf_filename: "he.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/he.tzf.gz",
        sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365",
        gz_size_bytes: 37799563,
        ui_languages: &["he"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-fa",
        name: "TinyASR Persian",
        description: "Telegram TinyASR INT4 Zapformer pack for Persian with ZWNJ preservation and inline English.",
        tzf_filename: "fa.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz",
        sha256: "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f",
        gz_size_bytes: 35815690,
        ui_languages: &["fa"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-en-fa",
        name: "TinyASR English, Persian",
        description: "Telegram TinyASR INT4 bilingual pack for English and Persian with automatic language detection.",
        tzf_filename: "en-fa.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-fa.tzf.gz",
        sha256: "026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411",
        gz_size_bytes: 30111631,
        ui_languages: &["en", "fa"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-uz",
        name: "TinyASR Uzbek",
        description: "Telegram TinyASR INT4 pack for Uzbek (Latin & Cyrillic scripts).",
        tzf_filename: "uz.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/uz.tzf.gz",
        sha256: "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546",
        gz_size_bytes: 34192838,
        ui_languages: &["uz"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-en-km",
        name: "TinyASR Khmer",
        description: "Telegram TinyASR INT4 pack for Khmer with inline English support.",
        tzf_filename: "en-km.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-km.tzf.gz",
        sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
        gz_size_bytes: 30127841,
        ui_languages: &["km"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-kk-ky",
        name: "TinyASR Kazakh, Kyrgyz",
        description: "Telegram TinyASR INT4 pack for Kazakh and Kyrgyz with Russian and English code-switching.",
        tzf_filename: "kk-ky.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/kk-ky.tzf.gz",
        sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12",
        gz_size_bytes: 37766858,
        ui_languages: &["kk", "ky"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-th-lo",
        name: "TinyASR Thai, Lao",
        description: "Telegram TinyASR INT4 pack for Thai and Lao with inline English code-switching.",
        tzf_filename: "th-lo.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/th-lo.tzf.gz",
        sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8",
        gz_size_bytes: 36804870,
        ui_languages: &["th", "lo"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-my",
        name: "TinyASR Burmese",
        description: "Telegram TinyASR INT4 pack for Burmese (Myanmar script) with inline English.",
        tzf_filename: "my.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/my.tzf.gz",
        sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
        gz_size_bytes: 35838550,
        ui_languages: &["my"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-gu-bn-pa-si-or-as",
        name: "TinyASR East Indic & Sinhala",
        description: "Telegram TinyASR INT4 pack for Gujarati, Bengali, Punjabi, Sinhala, Odia, and Assamese.",
        tzf_filename: "gu-bn-pa-si-or-as.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/gu-bn-pa-si-or-as.tzf.gz",
        sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
        gz_size_bytes: 38290793,
        ui_languages: &["gu", "bn", "pa", "si", "or", "as"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ta-te-kn-ml",
        name: "TinyASR Dravidian (TA/TE/KN/ML)",
        description: "Telegram TinyASR INT4 pack for Tamil, Telugu, Kannada, and Malayalam.",
        tzf_filename: "ta-te-kn-ml.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ta-te-kn-ml.tzf.gz",
        sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
        gz_size_bytes: 38749394,
        ui_languages: &["ta", "te", "kn", "ml"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-hu-fi-et",
        name: "TinyASR Hungarian, Finnish, Estonian",
        description: "Telegram TinyASR INT4 pack for Hungarian, Finnish, and Estonian.",
        tzf_filename: "hu-fi-et.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/hu-fi-et.tzf.gz",
        sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
        gz_size_bytes: 37774766,
        ui_languages: &["hu", "fi", "et"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ro-sq",
        name: "TinyASR Romanian, Albanian",
        description: "Telegram TinyASR INT4 pack for Romanian and Albanian.",
        tzf_filename: "ro-sq.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ro-sq.tzf.gz",
        sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
        gz_size_bytes: 36809390,
        ui_languages: &["ro", "sq"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-el",
        name: "TinyASR Greek",
        description: "Telegram TinyASR INT4 pack for Greek with monotonic accents and inline English.",
        tzf_filename: "el.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/el.tzf.gz",
        sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
        gz_size_bytes: 35845004,
        ui_languages: &["el"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ka-hy",
        name: "TinyASR Georgian, Armenian",
        description: "Telegram TinyASR INT4 pack for Georgian and Armenian.",
        tzf_filename: "ka-hy.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ka-hy.tzf.gz",
        sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
        gz_size_bytes: 36813389,
        ui_languages: &["ka", "hy"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-lt-lv",
        name: "TinyASR Lithuanian, Latvian",
        description: "Telegram TinyASR INT4 pack for Lithuanian and Latvian.",
        tzf_filename: "lt-lv.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/lt-lv.tzf.gz",
        sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
        gz_size_bytes: 36807639,
        ui_languages: &["lt", "lv"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-ku",
        name: "TinyASR Kurdish (Kurmanji, Sorani)",
        description: "Telegram TinyASR INT4 pack for Kurdish (Kurmanji Latin & Sorani Arabic).",
        tzf_filename: "ku.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ku.tzf.gz",
        sha256: "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8",
        gz_size_bytes: 36787158,
        ui_languages: &["ku"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-tt-ba",
        name: "TinyASR Tatar, Bashkir",
        description: "Telegram TinyASR INT4 pack for Tatar and Bashkir with Russian and English code-switching.",
        tzf_filename: "tt-ba.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tt-ba.tzf.gz",
        sha256: "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052",
        gz_size_bytes: 37754681,
        ui_languages: &["tt", "ba"],
        supports_language_detection: true,
    },
    TinyAsrPackSpec {
        id: "tinyasr-mn",
        name: "TinyASR Mongolian",
        description: "Telegram TinyASR INT4 pack for Mongolian (Cyrillic) with Russian and English code-switching.",
        tzf_filename: "mn.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/mn.tzf.gz",
        sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
        gz_size_bytes: 36715471,
        ui_languages: &["mn"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-tg",
        name: "TinyASR Tajik",
        description: "Telegram TinyASR INT4 pack for Tajik (Cyrillic) with Russian and English code-switching.",
        tzf_filename: "tg.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tg.tzf.gz",
        sha256: "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69",
        gz_size_bytes: 36742394,
        ui_languages: &["tg"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-tk",
        name: "TinyASR Turkmen",
        description: "Telegram TinyASR INT4 pack for Turkmen (Latin) with Russian and English code-switching.",
        tzf_filename: "tk.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tk.tzf.gz",
        sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
        gz_size_bytes: 36778359,
        ui_languages: &["tk"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-am",
        name: "TinyASR Amharic",
        description: "Telegram TinyASR INT4 pack for Amharic (Ge'ez script) with inline English.",
        tzf_filename: "am.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/am.tzf.gz",
        sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
        gz_size_bytes: 36730123,
        ui_languages: &["am"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-be",
        name: "TinyASR Belarusian",
        description: "Telegram TinyASR INT4 pack for Belarusian with Russian and English code-switching.",
        tzf_filename: "be.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/be.tzf.gz",
        sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
        gz_size_bytes: 36771925,
        ui_languages: &["be"],
        supports_language_detection: false,
    },
    TinyAsrPackSpec {
        id: "tinyasr-bn",
        name: "TinyASR Bengali",
        description: "Telegram TinyASR INT4 dedicated pack for Bengali with inline English.",
        tzf_filename: "bn.tzf",
        gz_url: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/bn.tzf.gz",
        sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
        gz_size_bytes: 35834382,
        ui_languages: &["bn"],
        supports_language_detection: false,
    },
];

pub fn tinyasr_dir(models_dir: &Path) -> PathBuf {
    models_dir.join(TINYASR_SUBDIR)
}

pub fn pack_for_id(model_id: &str) -> Option<&'static TinyAsrPackSpec> {
    TINYASR_PACKS.iter().find(|pack| pack.id == model_id)
}

pub fn is_auto_zh_en(model_id: &str) -> bool {
    model_id == TINYASR_AUTO_ZH_EN_ID
}

/// The `.tzf` pack(s) required on disk to run `model_id`.
pub fn required_packs(model_id: &str) -> Option<Vec<&'static TinyAsrPackSpec>> {
    if is_auto_zh_en(model_id) {
        Some(vec![
            pack_for_id("tinyasr-zh")?,
            pack_for_id("tinyasr-en-ru-uk")?,
        ])
    } else {
        pack_for_id(model_id).map(|pack| vec![pack])
    }
}

/// Build the full TinyASR model catalog (1 flagship ZH+EN auto bundle + all 38
/// official language packs) for registration in [`crate::managers::model::ModelManager`].
pub fn catalog_models() -> Vec<ModelInfo> {
    let mut list = Vec::with_capacity(TINYASR_PACKS.len() + 1);

    // Flagship recommended dual-pack bilingual bundle: Chinese + English auto-detect.
    list.push(ModelInfo {
        id: TINYASR_AUTO_ZH_EN_ID.to_string(),
        name: "TinyASR Auto (ZH + EN)".to_string(),
        description: "Telegram TinyASR CPU bundle combining Mandarin Chinese (zh.tzf) and English (en-ru-uk.tzf) with automatic TinyLID language detection and live streaming (~75 MB total, zero GPU VRAM).".to_string(),
        filename: TINYASR_AUTO_ZH_EN_FILENAME.to_string(),
        url: Some(pack_for_id("tinyasr-zh").map(|p| p.gz_url).unwrap_or_default().to_string()),
        sha256: None,
        size_mb: 74,
        is_downloaded: false,
        is_downloading: false,
        partial_size: 0,
        is_directory: false,
        engine_type: EngineType::TinyAsr,
        accuracy_score: 0.90,
        speed_score: 0.96,
        supports_translation: false,
        supports_streaming: true,
        is_recommended: true,
        recommended_rank: Some(3),
        supported_languages: vec![
            "zh-Hans".to_string(),
            "zh-Hant".to_string(),
            "en".to_string(),
        ],
        supports_language_selection: true,
        is_custom: false,
        local_path: None,
        local_folder: None,
        is_cleanup_specialist: false,
        is_legacy: false,
        is_retired: false,
        replacement_id: None,
        supports_language_detection: true,
    });

    for pack in TINYASR_PACKS {
        let size_mb = pack.gz_size_bytes.div_ceil(1024 * 1024);
        list.push(ModelInfo {
            id: pack.id.to_string(),
            name: pack.name.to_string(),
            description: pack.description.to_string(),
            filename: format!("{}/{}", TINYASR_SUBDIR, pack.tzf_filename),
            url: Some(pack.gz_url.to_string()),
            sha256: Some(pack.sha256.to_string()),
            size_mb,
            is_downloaded: false,
            is_downloading: false,
            partial_size: 0,
            is_directory: false,
            engine_type: EngineType::TinyAsr,
            accuracy_score: 0.88,
            speed_score: 0.96,
            supports_translation: false,
            supports_streaming: true,
            is_recommended: false,
            recommended_rank: None,
            supported_languages: pack.ui_languages.iter().map(|s| (*s).to_string()).collect(),
            supports_language_selection: pack.ui_languages.len() > 1,
            is_custom: false,
            local_path: None,
            local_folder: None,
            is_cleanup_specialist: false,
            is_legacy: false,
            is_retired: false,
            replacement_id: None,
            supports_language_detection: pack.supports_language_detection,
        });
    }

    list
}
