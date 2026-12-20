use crate::AppState;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::path::BaseDirectory;
use tauri::AppHandle;
use tauri::Manager;
use tokio::fs;

fn flatten_json(value: &Value, prefix: &str, out: &mut HashMap<String, Value>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten_json(v, &key, out);
            }
        }
        Value::Array(arr) => {
            for (i, v) in arr.iter().enumerate() {
                let key = format!("{prefix}[{i}]");
                flatten_json(v, &key, out);
            }
        }
        // String, Number, Bool, Null -> store as Value
        _ => {
            out.insert(prefix.to_string(), value.clone());
        }
    }
}

pub async fn load_translations_for_language(
    language: &str,
    app_handle: &AppHandle,
    state: &tauri::State<'_, AppState>,
) -> anyhow::Result<()> {
    let filename = format!("{language}.json");

    // 1. Try bundled resource directory (production builds)
    let resource_path = app_handle
        .path()
        .resolve(format!("translations/{filename}"), BaseDirectory::Resource)
        .ok();

    // 2. Fallback to Cargo manifest translations directory (tauri dev mode)
    let dev_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("translations")
        .join(&filename);

    let json_str = if let Some(ref p) = resource_path {
        if fs::try_exists(p).await.unwrap_or(false) {
            eprintln!("Loading translations from resource path: {}", p.display());
            fs::read_to_string(p).await?
        } else if fs::try_exists(&dev_path).await.unwrap_or(false) {
            eprintln!("Loading translations from dev path: {}", dev_path.display());
            fs::read_to_string(&dev_path).await?
        } else {
            anyhow::bail!("Translation file not found in resource or dev path: {}", filename);
        }
    } else if fs::try_exists(&dev_path).await.unwrap_or(false) {
        eprintln!("Loading translations from dev path: {}", dev_path.display());
        fs::read_to_string(&dev_path).await?
    } else {
        anyhow::bail!("Translation file not found: {}", filename);
    };

    let root: Value = serde_json::from_str(&json_str)?;

    // Dot-notation ile düzleştir
    let mut flat: HashMap<String, Value> = HashMap::new();
    flatten_json(&root, "", &mut flat);

    eprintln!("Loaded {} translation keys for '{}'", flat.len(), language);

    // AppState içindeki HashMap<String, Value>'ya yaz
    {
        let mut guard = state.translations.lock().await;
        *guard = flat;
    }

    Ok(())
}

