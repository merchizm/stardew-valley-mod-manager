import { invoke } from "@tauri-apps/api/core";
import type { GameInfo } from '../types';

export class SettingsManager {
  private currentLanguage = 'tr';
  private onGamePathChanged?: () => Promise<void>;
  
  setOnGamePathChanged(callback: () => Promise<void>) {
    this.onGamePathChanged = callback;
  }
  
  async loadSettings() {
    try {
      // Load current game path
      const gameInfo = await invoke<GameInfo | null>('get_game_path');
      const pathInput = document.getElementById('game-path') as HTMLInputElement;
      if (pathInput) {
        pathInput.value = gameInfo ? gameInfo.game_path : '';
      }
      
      // Load language setting
      const langSelect = document.getElementById('language-select') as HTMLSelectElement;
      if (langSelect) {
        langSelect.value = this.currentLanguage;
      }
      
    } catch (error) {
      console.error('Error loading settings:', error);
    }
  }
  
  init() {
    // Language selector
    const langSelect = document.getElementById('language-select') as HTMLSelectElement;
    if (langSelect) {
      langSelect.addEventListener('change', (e) => {
        const newLang = (e.target as HTMLSelectElement).value;
        this.changeLanguage(newLang);
      });
    }

    // Browse game path button
    const browseBtn = document.getElementById('browse-game-path');
    if (browseBtn) {
      browseBtn.addEventListener('click', () => {
        this.browseGamePath();
      });
    }
  }
  
  async browseGamePath() {
    try {
      const gameInfo = await invoke<GameInfo | null>('browse_game_path');
      if (gameInfo) {
        const pathInput = document.getElementById('game-path') as HTMLInputElement;
        if (pathInput) {
          pathInput.value = gameInfo.game_path;
        }
        if (this.onGamePathChanged) {
          await this.onGamePathChanged();
        }
      }
    } catch (error) {
      console.error('Error browsing game path:', error);
    }
  }
  
  async changeLanguage(language: string) {
    try {
      await invoke('change_language', { language });
      // Language change will be handled by the event listener
    } catch (error) {
      console.error('Error changing language:', error);
    }
  }
  
  getCurrentLanguage(): string {
    return this.currentLanguage;
  }
  
  setCurrentLanguage(language: string) {
    this.currentLanguage = language;
  }
}