// Types for our Rust backend responses
export interface GameInfo {
  game_path: string;
  smapi_path?: string;
  has_smapi: boolean;
}

export interface ModInfo {
  name: string;
  version?: string;
  author?: string;
  description?: string;
  path: string;
  folder_name: string;
  has_manifest: boolean;
  manifest_data?: any;
}

export interface ModList {
  active: ModInfo[];
  deactivated: ModInfo[];
  invalid: ModInfo[];
}

export interface LanguageResponse {
  language: string;
  translations: Record<string, any>;
}

export interface ThemeResponse {
  theme: string;
}

export interface ModProfile {
  id: string;
  name: string;
  description: string;
  enabled_mods: string[];
  last_used: number;
  created_at: number;
}

export interface ProfilesData {
  active_profile_id: string;
  profiles: ModProfile[];
}

export type ModCategory = 'active' | 'deactivated' | 'invalid';