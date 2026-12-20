use crate::profiles::{ModProfile, ProfilesData};
use crate::{AppSettings, AppState, GameInfo, ModList};
use tauri::{AppHandle, Emitter, State, WebviewWindow};

#[tauri::command]
pub async fn get_game_path(
    state: State<'_, AppState>,
) -> Result<Option<GameInfo>, String> {
    let game_info = state.game_info.lock().await;
    Ok(game_info.clone())
}

#[tauri::command]
pub async fn browse_game_path(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<GameInfo>, String> {
    let picked = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder())
        .await
        .map_err(|e| format!("Failed to open folder dialog: {}", e))?;

    let Some(folder) = picked else {
        return Ok(None);
    };

    let info = crate::game::inspect_game_path(&folder)
        .map_err(|e| format!("Invalid game folder: {}", e))?;

    {
        let mut game_info = state.game_info.lock().await;
        *game_info = Some(info.clone());
    }

    {
        let mut settings = state.settings.lock().await;
        settings.game_path = Some(info.game_path.clone());
    }

    if let Err(e) = crate::settings::save_app_settings(&app_handle, &state).await {
        eprintln!("Failed to save game path to settings: {}", e);
    }

    // Sync active profile with mods in the newly selected game path
    crate::profiles::sync_active_profile_from_disk(&info.game_path, &app_handle, &state).await;

    Ok(Some(info))
}

#[tauri::command]
pub async fn scan_mods(
    state: State<'_, AppState>,
) -> Result<Option<ModList>, String> {
    let game_info = state.game_info.lock().await;
    if let Some(ref game_info) = *game_info {
        eprintln!("Scanning mods in: {}", game_info.game_path);
        match crate::mods::scan_mods(&game_info.game_path).await {
            Ok(mods) => {
                eprintln!("Found {} active, {} deactivated, {} invalid mods", 
                    mods.active.len(), mods.deactivated.len(), mods.invalid.len());
                Ok(Some(mods))
            },
            Err(e) => {
                eprintln!("Failed to scan mods: {}", e);
                Err(format!("Failed to scan mods: {}", e))
            },
        }
    } else {
        eprintln!("No game info available for mod scanning");
        Ok(None)
    }
}

#[tauri::command]
pub async fn toggle_mod(
    mod_path: String,
    is_active: bool,
    game_path: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let result = if is_active {
        crate::mods::move_mod_to_deactivated(&mod_path, &game_path).await
    } else {
        crate::mods::move_mod_to_active(&mod_path, &game_path).await
    }
    .map_err(|e| format!("Failed to toggle mod: {}", e))?;

    if result {
        crate::profiles::sync_active_profile_from_disk(&game_path, &app_handle, &state).await;
    }

    Ok(result)
}

#[tauri::command]
pub async fn delete_mod(
    mod_path: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let folder_name = std::path::Path::new(&mod_path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string());

    let result = crate::mods::delete_mod(&mod_path)
        .await
        .map_err(|e| format!("Failed to delete mod: {}", e))?;

    if result {
        if let Some(name) = folder_name {
            crate::profiles::remove_mod_from_all_profiles(&name, &app_handle, &state).await;
        }
    }

    Ok(result)
}

#[tauri::command]
pub async fn start_game(
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<bool, String> {
    let game_info = state.game_info.lock().await;
    if let Some(ref game_info) = *game_info {
        crate::game::start_game(game_info, &window).await
            .map_err(|e| format!("Failed to start game: {}", e))
    } else {
        Err("Game path not found".to_string())
    }
}

#[tauri::command]
pub async fn start_vanilla_game(
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<bool, String> {
    let game_info = state.game_info.lock().await;
    if let Some(ref game_info) = *game_info {
        crate::game::start_vanilla_game(game_info, &window).await
            .map_err(|e| format!("Failed to start vanilla game: {}", e))
    } else {
        Err("Game path not found".to_string())
    }
}

#[tauri::command]
pub async fn open_folder(
    folder_type: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let game_info = state.game_info.lock().await;
    if let Some(ref game_info) = *game_info {
        crate::game::open_folder(&folder_type, &game_info.game_path).await
            .map_err(|e| format!("Failed to open folder: {}", e))
    } else {
        Err("Game path not found".to_string())
    }
}

#[tauri::command]
pub async fn check_game_status() -> Result<bool, String> {
    crate::game::check_game_running().await
        .map_err(|e| format!("Failed to check game status: {}", e))
}

#[tauri::command]
pub async fn change_language(
    language: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<bool, String> {
    // Load translations
    if let Err(e) = crate::translations::load_translations_for_language(&language, &app_handle, &state).await {
        return Err(format!("Failed to load translations: {}", e));
    }
    
    // Update settings
    {
        let mut settings = state.settings.lock().await;
        settings.language = language.clone();
    }
    
    // Save settings
    if let Err(e) = crate::settings::save_app_settings(&app_handle, &state).await {
        eprintln!("Failed to save settings: {}", e);
    }
    
    // Emit language changed event
    let translations = state.translations.lock().await;
    let _ = window.emit("language-changed", serde_json::json!({
        "language": language,
        "translations": translations.clone()
    }));
    
    Ok(true)
}

#[tauri::command]
pub async fn get_language(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let settings = state.settings.lock().await;
    let translations = state.translations.lock().await;
    
    let current_translations = translations.clone();
    
    Ok(serde_json::json!({
        "language": settings.language,
        "translations": current_translations
    }))
}

#[tauri::command]
pub async fn change_theme(
    theme: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<bool, String> {
    // Update settings
    {
        let mut settings = state.settings.lock().await;
        settings.theme = theme.clone();
    }
    
    // Save settings
    if let Err(e) = crate::settings::save_app_settings(&app_handle, &state).await {
        eprintln!("Failed to save settings: {}", e);
        return Err(format!("Failed to save theme settings: {}", e));
    }
    
    // Emit theme changed event
    let _ = window.emit("theme-changed", serde_json::json!({
        "theme": theme
    }));
    
    Ok(true)
}

#[tauri::command]
pub async fn get_theme(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let settings = state.settings.lock().await;
    Ok(serde_json::json!({
        "theme": settings.theme
    }))
}

#[tauri::command]
pub async fn load_settings(
    app_handle: AppHandle,
    _state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    crate::settings::load_app_settings(&app_handle).await
        .map_err(|e| format!("Failed to load settings: {}", e))
}

#[tauri::command]
pub async fn save_settings(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    crate::settings::save_app_settings(&app_handle, &state).await
        .map_err(|e| format!("Failed to save settings: {}", e))
        .map(|_| true)
}

#[tauri::command]
pub async fn get_profiles(
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let data = state.profiles.lock().await;
    Ok(data.clone())
}

#[tauri::command]
pub async fn create_profile(
    name: String,
    description: String,
    copy_active: bool,
    enabled_mods: Option<Vec<String>>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Profile name cannot be empty".to_string());
    }

    let initial_mods = if let Some(explicit_mods) = enabled_mods {
        explicit_mods
    } else if copy_active {
        let game_path_opt = state.game_info.lock().await.as_ref().map(|g| g.game_path.clone());
        if let Some(gp) = game_path_opt {
            let scanned = crate::mods::scan_mods(&gp).await.ok();
            if let Some(list) = scanned {
                list.active.into_iter().map(|m| m.folder_name).collect()
            } else {
                let data = state.profiles.lock().await;
                data.profiles
                    .iter()
                    .find(|p| p.id == data.active_profile_id)
                    .map(|p| p.enabled_mods.clone())
                    .unwrap_or_default()
            }
        } else {
            let data = state.profiles.lock().await;
            data.profiles
                .iter()
                .find(|p| p.id == data.active_profile_id)
                .map(|p| p.enabled_mods.clone())
                .unwrap_or_default()
        }
    } else {
        Vec::new()
    };

    let now = crate::profiles::now_secs();
    let new_profile = ModProfile {
        id: format!("profile_{}", crate::profiles::now_millis()),
        name: trimmed_name.to_string(),
        description: description.trim().to_string(),
        enabled_mods: initial_mods,
        last_used: 0,
        created_at: now,
    };

    let snapshot = {
        let mut data = state.profiles.lock().await;
        data.profiles.push(new_profile);
        data.clone()
    };

    crate::profiles::save_profiles_to_file(&app_handle, &snapshot)
        .await
        .map_err(|e| format!("Failed to save profiles: {}", e))?;

    Ok(snapshot)
}

#[tauri::command]
pub async fn update_profile(
    profile_id: String,
    name: String,
    description: String,
    enabled_mods: Option<Vec<String>>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Profile name cannot be empty".to_string());
    }

    let (snapshot, mods_to_apply) = {
        let mut data = state.profiles.lock().await;
        let is_active = data.active_profile_id == profile_id;
        let profile = data
            .profiles
            .iter_mut()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| "Profile not found".to_string())?;

        profile.name = trimmed_name.to_string();
        profile.description = description.trim().to_string();

        let apply = if let Some(mods) = enabled_mods {
            profile.enabled_mods = mods.clone();
            if is_active {
                Some(mods)
            } else {
                None
            }
        } else {
            None
        };

        (data.clone(), apply)
    };

    if let Some(mods) = mods_to_apply {
        let game_path_opt = state.game_info.lock().await.as_ref().map(|g| g.game_path.clone());
        if let Some(gp) = game_path_opt {
            crate::profiles::apply_profile_mods_to_disk(&mods, &gp)
                .await
                .map_err(|e| format!("Failed to apply updated profile mods: {}", e))?;
        }
    }

    crate::profiles::save_profiles_to_file(&app_handle, &snapshot)
        .await
        .map_err(|e| format!("Failed to save profiles: {}", e))?;

    Ok(snapshot)
}

#[tauri::command]
pub async fn activate_profile(
    profile_id: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let game_path_opt = state.game_info.lock().await.as_ref().map(|g| g.game_path.clone());

    // First sync outgoing active profile with disk so recent changes aren't lost
    if let Some(ref gp) = game_path_opt {
        crate::profiles::sync_active_profile_from_disk(gp, &app_handle, &state).await;
    }

    let target_mods = {
        let data = state.profiles.lock().await;
        let target = data
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| "Profile not found".to_string())?;
        target.enabled_mods.clone()
    };

    // Apply target profile's mod list to disk if game path is configured
    if let Some(ref gp) = game_path_opt {
        crate::profiles::apply_profile_mods_to_disk(&target_mods, gp)
            .await
            .map_err(|e| format!("Failed to switch profile mods: {}", e))?;
    }

    let now = crate::profiles::now_secs();
    let snapshot = {
        let mut data = state.profiles.lock().await;
        data.active_profile_id = profile_id.clone();
        if let Some(target) = data.profiles.iter_mut().find(|p| p.id == profile_id) {
            target.last_used = now;
        }
        data.clone()
    };

    crate::profiles::save_profiles_to_file(&app_handle, &snapshot)
        .await
        .map_err(|e| format!("Failed to save profiles: {}", e))?;

    Ok(snapshot)
}

#[tauri::command]
pub async fn duplicate_profile(
    profile_id: String,
    copy_suffix: Option<String>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let suffix = copy_suffix.unwrap_or_else(|| "Copy".to_string());
    let now = crate::profiles::now_secs();

    let snapshot = {
        let mut data = state.profiles.lock().await;
        let source = data
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| "Profile not found".to_string())?
            .clone();

        let duplicated = ModProfile {
            id: format!("profile_{}", crate::profiles::now_millis()),
            name: format!("{} ({})", source.name, suffix),
            description: source.description,
            enabled_mods: source.enabled_mods,
            last_used: 0,
            created_at: now,
        };

        data.profiles.push(duplicated);
        data.clone()
    };

    crate::profiles::save_profiles_to_file(&app_handle, &snapshot)
        .await
        .map_err(|e| format!("Failed to save profiles: {}", e))?;

    Ok(snapshot)
}

#[tauri::command]
pub async fn delete_profile(
    profile_id: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProfilesData, String> {
    let snapshot = {
        let mut data = state.profiles.lock().await;
        if data.profiles.len() <= 1 {
            return Err("Cannot delete the last remaining profile".to_string());
        }
        if data.active_profile_id == profile_id {
            return Err("Cannot delete the currently active profile".to_string());
        }
        let before_len = data.profiles.len();
        data.profiles.retain(|p| p.id != profile_id);
        if data.profiles.len() == before_len {
            return Err("Profile not found".to_string());
        }
        data.clone()
    };

    crate::profiles::save_profiles_to_file(&app_handle, &snapshot)
        .await
        .map_err(|e| format!("Failed to save profiles: {}", e))?;

    Ok(snapshot)
}