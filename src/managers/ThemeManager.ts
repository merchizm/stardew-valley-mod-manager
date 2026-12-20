import { invoke } from "@tauri-apps/api/core";

export class ThemeManager {
  private currentTheme = 'default';
  
  init() {
    // Set up theme selector buttons
    document.querySelectorAll('.theme-option').forEach(btn => {
      btn.addEventListener('click', (e) => {
        const theme = (e.currentTarget as HTMLElement).dataset.theme;
        if (theme) {
          this.switchTheme(theme);
        }
      });
    });
  }
  
  async switchTheme(theme: string) {
    try {
      await invoke('change_theme', { theme });
      this.applyTheme(theme);
      this.currentTheme = theme;
    } catch (error) {
      console.error('Error switching theme:', error);
    }
  }
  
  applyTheme(theme: string) {
    // Set data attribute for theme
    document.body.setAttribute('data-theme', theme);
    
    // Update active theme button in Settings
    document.querySelectorAll('.theme-option').forEach(btn => {
      btn.classList.remove('active');
    });
    document.querySelector(`.theme-option[data-theme="${theme}"]`)?.classList.add('active');
    
    // Load theme CSS
    const existingThemeLink = document.getElementById('theme-css') as HTMLLinkElement;
    if (existingThemeLink) {
      existingThemeLink.remove();
    }
    
    const themeLink = document.createElement('link');
    themeLink.id = 'theme-css';
    themeLink.rel = 'stylesheet';
    themeLink.href = `/themes/${theme}.css`;
    document.head.appendChild(themeLink);
    
    this.currentTheme = theme;
  }
  
  getCurrentTheme(): string {
    return this.currentTheme;
  }
  
  setCurrentTheme(theme: string) {
    this.currentTheme = theme;
  }
}