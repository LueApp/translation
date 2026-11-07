use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Persistent user configuration, stored at ~/.config/ai-translate/config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Active backend: "mymemory" (free, no key) | "ai" (your key) | "libre" | "google"
    pub provider: String,
    /// Ordered sources. Empty keeps the legacy single-provider settings active.
    pub sources: Vec<SourceConfig>,
    /// source language code, or "auto"
    pub source_lang: String,
    /// target language code (e.g. "zh-CN", "en")
    pub target_lang: String,
    /// tesseract language(s) for OCR, e.g. "eng" or "eng+chi_sim"
    pub ocr_langs: String,

    /// OpenAI-compatible AI backend (DeepSeek / Kimi / GLM / Qwen / Doubao / OpenAI…).
    /// `ai_base_url` must include the version path; "/chat/completions" is appended.
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_key: String,

    /// LibreTranslate endpoint + optional key (used when provider = "libre").
    pub libre_url: String,
    pub libre_key: String,

    /// Optional HTTP/SOCKS proxy for ALL backends, e.g.
    /// "http://127.0.0.1:7890" or "socks5://127.0.0.1:7891".
    /// Empty uses environment proxy settings; "direct" disables proxies.
    /// Needed to reach providers blocked on your network (e.g. Google).
    pub proxy_url: String,

    pub font_size: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            provider: "mymemory".to_string(),
            sources: Vec::new(),
            source_lang: "auto".to_string(),
            target_lang: "zh-CN".to_string(),
            ocr_langs: "eng".to_string(),
            ai_base_url: "https://api.deepseek.com/v1".to_string(),
            ai_model: "deepseek-chat".to_string(),
            ai_key: String::new(),
            // Public libretranslate.com now requires an API key; this mirror is
            // free and keyless. Override per `libre_url` if you self-host.
            libre_url: "https://translate.disroot.org".to_string(),
            libre_key: String::new(),
            proxy_url: String::new(),
            font_size: 16.0,
        }
    }
}

/// One translation attempt. AI and Libre entries can each use separate credentials.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceConfig {
    pub provider: String,
    pub label: String,
    pub timeout_secs: u64,
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_key: String,
    pub libre_url: String,
    pub libre_key: String,
    /// Empty inherits the global proxy; "direct" bypasses all proxies.
    pub proxy_url: String,
}

impl Default for SourceConfig {
    fn default() -> Self {
        Self {
            provider: "mymemory".into(),
            label: String::new(),
            timeout_secs: 40,
            ai_base_url: String::new(),
            ai_model: String::new(),
            ai_key: String::new(),
            libre_url: String::new(),
            libre_key: String::new(),
            proxy_url: String::new(),
        }
    }
}

impl Config {
    pub fn dir() -> Result<PathBuf> {
        let base = directories::BaseDirs::new().context("no home dir")?;
        Ok(base.config_dir().join("ai-translate"))
    }

    pub fn path() -> Result<PathBuf> {
        Ok(Self::dir()?.join("config.toml"))
    }

    /// Load config, creating a default file on first run.
    pub fn load() -> Result<Config> {
        let path = Self::path()?;
        if !path.exists() {
            let cfg = Config::default();
            cfg.save()?;
            return Ok(cfg);
        }
        Self::read_from(&path)
    }

    pub fn read_from(path: &Path) -> Result<Config> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let cfg: Config =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::dir()?;
        std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
        self.write_to(&Self::path()?)
    }

    /// Settings backups include credentials, so restrict access to their owner.
    pub fn write_to(&self, path: &Path) -> Result<()> {
        let text = toml::to_string_pretty(self)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .with_context(|| format!("opening {}", path.display()))?;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(text.as_bytes())
            .with_context(|| format!("writing {}", path.display()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestFile(PathBuf);

    impl TestFile {
        fn new() -> Self {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            Self(std::env::temp_dir().join(format!(
                "ai-translate-settings-{}-{nonce}.toml",
                std::process::id()
            )))
        }
    }

    impl Drop for TestFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn settings_file_round_trip_preserves_all_fields_and_credentials() {
        let cfg = Config {
            provider: "ai".into(),
            source_lang: "ja".into(),
            target_lang: "en".into(),
            ocr_langs: "eng+jpn".into(),
            ai_base_url: "https://example.com/v1".into(),
            ai_model: "custom-model".into(),
            ai_key: "key-with-\"quotes\"\nand-newline".into(),
            libre_url: "https://example.com/translate".into(),
            libre_key: "libre-secret".into(),
            proxy_url: "socks5://127.0.0.1:7891".into(),
            font_size: 22.0,
            sources: vec![
                SourceConfig {
                    provider: "ai".into(),
                    label: "主源".into(),
                    ai_key: "source-secret".into(),
                    timeout_secs: 7,
                    ..SourceConfig::default()
                },
                SourceConfig::default(),
            ],
        };
        let file = TestFile::new();
        cfg.write_to(&file.0).unwrap();
        let imported = Config::read_from(&file.0).unwrap();
        assert_eq!(
            toml::to_string(&imported).unwrap(),
            toml::to_string(&cfg).unwrap()
        );
        assert_eq!(
            std::fs::metadata(&file.0).unwrap().permissions().mode() & 0o777,
            0o600
        );

        // Re-exporting replaces the backup and also restricts an existing file.
        std::fs::set_permissions(&file.0, std::fs::Permissions::from_mode(0o644)).unwrap();
        Config::default().write_to(&file.0).unwrap();
        assert_eq!(
            toml::to_string(&Config::read_from(&file.0).unwrap()).unwrap(),
            toml::to_string(&Config::default()).unwrap()
        );
        assert_eq!(
            std::fs::metadata(&file.0).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn import_reports_invalid_and_missing_files() {
        let file = TestFile::new();
        assert!(Config::read_from(&file.0).is_err());
        for invalid in ["not valid TOML", "font_size = 'large'", "sources = 3"] {
            std::fs::write(&file.0, invalid).unwrap();
            assert!(Config::read_from(&file.0).is_err());
        }
        std::fs::write(&file.0, "provider = 'ai'\nai_key = 'legacy-key'").unwrap();
        let imported = Config::read_from(&file.0).unwrap();
        assert_eq!(imported.ai_key, "legacy-key");
        assert!(imported.sources.is_empty());
        assert_eq!(imported.font_size, Config::default().font_size);
    }

    #[test]
    fn legacy_config_and_source_sequence_round_trip() {
        let legacy: Config = toml::from_str("provider = 'ai'\nai_key = 'old-key'").unwrap();
        assert!(legacy.sources.is_empty());
        let mut cfg = legacy;
        cfg.sources.push(SourceConfig {
            provider: "ai".into(),
            label: "Backup".into(),
            timeout_secs: 7,
            ai_key: "new-key".into(),
            proxy_url: "direct".into(),
            ..SourceConfig::default()
        });
        let saved = toml::to_string_pretty(&cfg).unwrap();
        let restored: Config = toml::from_str(&saved).unwrap();
        assert_eq!(restored.provider, "ai");
        assert_eq!(restored.sources[0].label, "Backup");
        assert_eq!(restored.sources[0].timeout_secs, 7);
        assert_eq!(restored.sources[0].ai_key, "new-key");
        assert_eq!(restored.sources[0].proxy_url, "direct");
    }
}
