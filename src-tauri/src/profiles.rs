use crate::AppState;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};
use tokio::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled_mods: Vec<String>,
    pub last_used: u64,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesData {
    pub active_profile_id: String,
    pub profiles: Vec<ModProfile>,
}

impl Default for ProfilesData {
    fn default() -> Self {
        let now = now_secs();
        Self {
            active_profile_id: "default".to_string(),
            profiles: vec![ModProfile {
                id: "default".to_string(),
                name: "Varsayılan Profil".to_string(),
                description: "Ana mod koleksiyonu".to_string(),
                enabled_mods: Vec::new(),
                last_used: now,
                created_at: now,
            }],
        }
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub async fn get_profiles_path(app_handle: &AppHandle) -> anyhow::Result<PathBuf> {
    let path = app_handle
        .path()
        .resolve("stardew_mod_manager_profiles.json", BaseDirectory::AppLocalData)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await?;
    }
    Ok(path)
}

pub async fn save_profiles_to_file(
    app_handle: &AppHandle,
    data: &ProfilesData,
) -> anyhow::Result<()> {
    let path = get_profiles_path(app_handle).await?;
    let content = serde_json::to_string_pretty(data)?;
    fs::write(&path, content).await?;
    Ok(())
}

pub async fn save_profiles_state(
    app_handle: &AppHandle,
    state: &tauri::State<'_, AppState>,
) -> anyhow::Result<()> {
    let snapshot = {
        let profiles = state.profiles.lock().await;
        profiles.clone()
    };
    save_profiles_to_file(app_handle, &snapshot).await
}

pub async fn load_profiles_data(
    app_handle: &AppHandle,
    language: &str,
    game_path: Option<&str>,
) -> anyhow::Result<ProfilesData> {
    let path = get_profiles_path(app_handle).await?;

    if fs::try_exists(&path).await? {
        let content = fs::read_to_string(&path).await?;
        let mut data: ProfilesData = serde_json::from_str(&content)?;

        if data.profiles.is_empty() {
            data = create_initial_profiles(language, game_path).await;
            save_profiles_to_file(app_handle, &data).await?;
        } else if !data.profiles.iter().any(|p| p.id == data.active_profile_id) {
            data.active_profile_id = data.profiles[0].id.clone();
            save_profiles_to_file(app_handle, &data).await?;
        }

        // If game_path exists, sync active profile's enabled_mods with actual Mods folder
        if let Some(gp) = game_path {
            let scanned = crate::mods::scan_mods(gp).await.ok();
            if let Some(mod_list) = scanned {
                let active_folders: Vec<String> =
                    mod_list.active.into_iter().map(|m| m.folder_name).collect();
                if let Some(active_profile) = data
                    .profiles
                    .iter_mut()
                    .find(|p| p.id == data.active_profile_id)
                {
                    active_profile.enabled_mods = active_folders;
                    let _ = save_profiles_to_file(app_handle, &data).await;
                }
            }
        }

        Ok(data)
    } else {
        let data = create_initial_profiles(language, game_path).await;
        save_profiles_to_file(app_handle, &data).await?;
        Ok(data)
    }
}

async fn create_initial_profiles(language: &str, game_path: Option<&str>) -> ProfilesData {
    let now = now_secs();
    let enabled_mods = if let Some(gp) = game_path {
        crate::mods::scan_mods(gp)
            .await
            .map(|list| list.active.into_iter().map(|m| m.folder_name).collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let (name, description) = if language == "en" {
        (
            "Default Profile".to_string(),
            "Main mod collection".to_string(),
        )
    } else {
        (
            "Varsayılan Profil".to_string(),
            "Ana mod koleksiyonu".to_string(),
        )
    };

    ProfilesData {
        active_profile_id: "default".to_string(),
        profiles: vec![ModProfile {
            id: "default".to_string(),
            name,
            description,
            enabled_mods,
            last_used: now,
            created_at: now,
        }],
    }
}

/// Applies the given list of enabled mod folder_names to disk by moving mods
/// between `Mods/` and `DeactivatedMods/`.
pub async fn apply_profile_mods_to_disk(
    enabled_mods: &[String],
    game_path: &str,
) -> anyhow::Result<()> {
    let mod_list = crate::mods::scan_mods(game_path)
        .await
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let enabled_set: HashSet<&str> = enabled_mods.iter().map(|s| s.as_str()).collect();

    // Deactivate currently active mods that are not in target profile
    for m in &mod_list.active {
        if !enabled_set.contains(m.folder_name.as_str()) {
            crate::mods::move_mod_to_deactivated(&m.path, game_path)
                .await
                .map_err(|e| anyhow::anyhow!("{}", e))?;
        }
    }

    // Activate currently deactivated mods that are in target profile
    for m in &mod_list.deactivated {
        if enabled_set.contains(m.folder_name.as_str()) {
            crate::mods::move_mod_to_active(&m.path, game_path)
                .await
                .map_err(|e| anyhow::anyhow!("{}", e))?;
        }
    }

    Ok(())
}

/// Syncs the currently active profile's `enabled_mods` list with the actual `Mods/` folder on disk.
pub async fn sync_active_profile_from_disk(
    game_path: &str,
    app_handle: &AppHandle,
    state: &tauri::State<'_, AppState>,
) {
    let scanned = crate::mods::scan_mods(game_path).await.ok();
    if let Some(mod_list) = scanned {
        let active_folders: Vec<String> =
            mod_list.active.into_iter().map(|m| m.folder_name).collect();
        {
            let mut data = state.profiles.lock().await;
            let active_id = data.active_profile_id.clone();
            if let Some(profile) = data.profiles.iter_mut().find(|p| p.id == active_id) {
                profile.enabled_mods = active_folders;
            }
        }
        let _ = save_profiles_state(app_handle, state).await;
    }
}

/// Removes a deleted mod folder name from all profiles.
pub async fn remove_mod_from_all_profiles(
    folder_name: &str,
    app_handle: &AppHandle,
    state: &tauri::State<'_, AppState>,
) {
    {
        let mut data = state.profiles.lock().await;
        for profile in &mut data.profiles {
            profile.enabled_mods.retain(|m| m != folder_name);
        }
    }
    let _ = save_profiles_state(app_handle, state).await;
}
