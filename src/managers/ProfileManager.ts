import { invoke } from "@tauri-apps/api/core";
import type { ModList, ModProfile, ProfilesData } from '../types';

export class ProfileManager {
  private profilesData: ProfilesData | null = null;
  private cachedModList: ModList | null = null;
  private editingProfileId: string | null = null;
  private t: (key: string) => string = (key) => key;
  private onProfileModsChanged?: () => Promise<void>;

  constructor(translationFunction?: (key: string) => string) {
    if (translationFunction) {
      this.t = translationFunction;
    }
  }

  setTranslationFunction(t: (key: string) => string) {
    this.t = t;
  }

  setCachedModList(modList: ModList | null) {
    this.cachedModList = modList;
  }

  setOnProfileModsChanged(callback: () => Promise<void>) {
    this.onProfileModsChanged = callback;
  }

  init() {
    const createBtn = document.getElementById('create-profile-btn');
    if (createBtn) {
      createBtn.addEventListener('click', () => this.openCreateModal());
    }

    const closeBtn = document.getElementById('close-profile-modal');
    if (closeBtn) {
      closeBtn.addEventListener('click', () => this.closeModal());
    }

    const cancelBtn = document.getElementById('cancel-profile-modal');
    if (cancelBtn) {
      cancelBtn.addEventListener('click', () => this.closeModal());
    }

    const modalOverlay = document.getElementById('profile-modal');
    if (modalOverlay) {
      modalOverlay.addEventListener('click', (e) => {
        if (e.target === modalOverlay) {
          this.closeModal();
        }
      });
    }

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && modalOverlay?.classList.contains('open')) {
        this.closeModal();
      }
    });

    const copyActiveCheckbox = document.getElementById('profile-copy-active') as HTMLInputElement | null;
    if (copyActiveCheckbox) {
      copyActiveCheckbox.addEventListener('change', () => {
        if (this.editingProfileId === null) {
          const activeSet = new Set(this.getCurrentlyActiveFolderNames());
          document
            .querySelectorAll<HTMLInputElement>('#profile-mods-checklist input[type="checkbox"]')
            .forEach((cb) => {
              cb.checked = copyActiveCheckbox.checked ? activeSet.has(cb.value) : false;
            });
        }
      });
    }

    const form = document.getElementById('profile-form') as HTMLFormElement | null;
    if (form) {
      form.addEventListener('submit', (e) => this.handleFormSubmit(e));
    }
  }

  async loadProfiles(): Promise<void> {
    try {
      const data = await invoke<ProfilesData>('get_profiles');
      this.profilesData = data;
      this.renderProfiles();
    } catch (error) {
      console.error('Error loading profiles:', error);
    }
  }

  renderProfiles() {
    const grid = document.getElementById('profiles-grid');
    if (!grid || !this.profilesData) return;

    grid.innerHTML = '';

    const { active_profile_id, profiles } = this.profilesData;

    profiles.forEach((profile) => {
      const isActive = profile.id === active_profile_id;

      const card = document.createElement('div');
      card.className = `profile-card${isActive ? ' active' : ''}`;

      // Header
      const header = document.createElement('div');
      header.className = 'profile-header';

      const nameEl = document.createElement('h3');
      nameEl.className = 'profile-name';
      nameEl.textContent = profile.name;
      header.appendChild(nameEl);

      if (isActive) {
        const badge = document.createElement('span');
        badge.className = 'profile-badge active-badge';
        badge.textContent = this.t('profiles.active_profile');
        header.appendChild(badge);
      }

      // Description
      const descEl = document.createElement('p');
      descEl.className = 'profile-description';
      descEl.textContent = profile.description || this.t('profiles.no_description');

      // Stats
      const statsEl = document.createElement('div');
      statsEl.className = 'profile-stats';

      const modCountEl = document.createElement('span');
      modCountEl.className = 'mod-count';
      modCountEl.textContent = `${profile.enabled_mods.length} ${this.t('profiles.mod_count_in_profile')}`;

      const lastUsedEl = document.createElement('span');
      lastUsedEl.className = 'last-used';
      lastUsedEl.textContent = this.formatLastUsed(profile.last_used);

      statsEl.appendChild(modCountEl);
      statsEl.appendChild(lastUsedEl);

      // Actions
      const actionsEl = document.createElement('div');
      actionsEl.className = 'profile-actions';

      const activateBtn = document.createElement('button');
      activateBtn.type = 'button';
      if (isActive) {
        activateBtn.className = 'btn btn-ghost btn-small';
        activateBtn.disabled = true;
        activateBtn.textContent = this.t('profiles.active_state');
      } else {
        activateBtn.className = 'btn btn-primary btn-small';
        activateBtn.textContent = this.t('profiles.set_active');
        activateBtn.addEventListener('click', () => this.activateProfile(profile.id));
      }

      const editBtn = document.createElement('button');
      editBtn.type = 'button';
      editBtn.className = 'btn btn-secondary btn-small';
      editBtn.textContent = this.t('profiles.edit');
      editBtn.addEventListener('click', () => this.openEditModal(profile));

      const duplicateBtn = document.createElement('button');
      duplicateBtn.type = 'button';
      duplicateBtn.className = 'btn btn-ghost btn-small';
      duplicateBtn.textContent = this.t('profiles.duplicate');
      duplicateBtn.addEventListener('click', () => this.duplicateProfile(profile.id));

      actionsEl.appendChild(activateBtn);
      actionsEl.appendChild(editBtn);
      actionsEl.appendChild(duplicateBtn);

      if (!isActive && profiles.length > 1) {
        const deleteBtn = document.createElement('button');
        deleteBtn.type = 'button';
        deleteBtn.className = 'btn btn-danger btn-small';
        deleteBtn.textContent = this.t('profiles.delete');
        deleteBtn.addEventListener('click', () => this.deleteProfile(profile));
        actionsEl.appendChild(deleteBtn);
      }

      card.appendChild(header);
      card.appendChild(descEl);
      card.appendChild(statsEl);
      card.appendChild(actionsEl);

      grid.appendChild(card);
    });
  }

  private formatLastUsed(timestampSecs: number): string {
    if (!timestampSecs) {
      return this.t('profiles.never_used');
    }
    const date = new Date(timestampSecs * 1000);
    const now = new Date();
    const isToday =
      date.getFullYear() === now.getFullYear() &&
      date.getMonth() === now.getMonth() &&
      date.getDate() === now.getDate();

    if (isToday) {
      return `${this.t('profiles.last_used')} ${this.t('profiles.today')}`;
    }
    return `${this.t('profiles.last_used')} ${date.toLocaleDateString()}`;
  }

  private getCurrentlyActiveFolderNames(): string[] {
    if (this.cachedModList) {
      return this.cachedModList.active.map((m) => m.folder_name);
    }
    if (this.profilesData) {
      const active = this.profilesData.profiles.find(
        (p) => p.id === this.profilesData!.active_profile_id
      );
      if (active) return [...active.enabled_mods];
    }
    return [];
  }

  private getAllAvailableMods(extraFolders: string[] = []): Array<{ folderName: string; label: string }> {
    const map = new Map<string, string>();
    if (this.cachedModList) {
      for (const m of this.cachedModList.active) {
        map.set(m.folder_name, m.name || m.folder_name);
      }
      for (const m of this.cachedModList.deactivated) {
        map.set(m.folder_name, m.name || m.folder_name);
      }
    }
    for (const folder of extraFolders) {
      if (!map.has(folder)) {
        map.set(folder, folder);
      }
    }
    return Array.from(map.entries())
      .map(([folderName, label]) => ({ folderName, label }))
      .sort((a, b) => a.label.localeCompare(b.label));
  }

  private populateModsChecklist(selectedFolders: string[]) {
    const group = document.getElementById('profile-mods-group');
    const checklist = document.getElementById('profile-mods-checklist');
    if (!group || !checklist) return;

    const allMods = this.getAllAvailableMods(selectedFolders);
    checklist.innerHTML = '';

    if (allMods.length === 0) {
      if (this.editingProfileId !== null) {
        group.style.display = 'flex';
        const emptyNote = document.createElement('div');
        emptyNote.style.fontSize = '12px';
        emptyNote.style.opacity = '0.85';
        emptyNote.textContent = this.t('profiles.no_mods_available');
        checklist.appendChild(emptyNote);
      } else {
        group.style.display = 'none';
      }
      return;
    }

    group.style.display = 'flex';
    const selectedSet = new Set(selectedFolders);

    for (const mod of allMods) {
      const label = document.createElement('label');
      label.className = 'profile-mod-check-item';

      const cb = document.createElement('input');
      cb.type = 'checkbox';
      cb.value = mod.folderName;
      cb.checked = selectedSet.has(mod.folderName);

      const text = document.createElement('span');
      text.textContent = mod.label;

      label.appendChild(cb);
      label.appendChild(text);
      checklist.appendChild(label);
    }
  }

  private getSelectedModsFromChecklist(): string[] | null {
    const checkboxes = document.querySelectorAll<HTMLInputElement>(
      '#profile-mods-checklist input[type="checkbox"]'
    );
    if (checkboxes.length === 0) {
      return null;
    }
    const selected: string[] = [];
    checkboxes.forEach((cb) => {
      if (cb.checked) {
        selected.push(cb.value);
      }
    });
    return selected;
  }

  private openCreateModal() {
    this.editingProfileId = null;

    const titleEl = document.getElementById('profile-modal-title');
    if (titleEl) titleEl.textContent = this.t('profiles.create_new');

    const nameInput = document.getElementById('profile-name-input') as HTMLInputElement | null;
    const descInput = document.getElementById('profile-desc-input') as HTMLTextAreaElement | null;
    const copyGroup = document.getElementById('profile-copy-group');
    const copyCheckbox = document.getElementById('profile-copy-active') as HTMLInputElement | null;

    if (nameInput) nameInput.value = '';
    if (descInput) descInput.value = '';
    if (copyGroup) copyGroup.style.display = 'flex';
    if (copyCheckbox) copyCheckbox.checked = true;

    this.populateModsChecklist(this.getCurrentlyActiveFolderNames());

    document.getElementById('profile-modal')?.classList.add('open');
    nameInput?.focus();
  }

  private openEditModal(profile: ModProfile) {
    this.editingProfileId = profile.id;

    const titleEl = document.getElementById('profile-modal-title');
    if (titleEl) titleEl.textContent = this.t('profiles.edit_title');

    const nameInput = document.getElementById('profile-name-input') as HTMLInputElement | null;
    const descInput = document.getElementById('profile-desc-input') as HTMLTextAreaElement | null;
    const copyGroup = document.getElementById('profile-copy-group');

    if (nameInput) nameInput.value = profile.name;
    if (descInput) descInput.value = profile.description;
    if (copyGroup) copyGroup.style.display = 'none';

    this.populateModsChecklist(profile.enabled_mods);

    document.getElementById('profile-modal')?.classList.add('open');
    nameInput?.focus();
  }

  private closeModal() {
    document.getElementById('profile-modal')?.classList.remove('open');
    this.editingProfileId = null;
  }

  private async handleFormSubmit(e: Event) {
    e.preventDefault();

    const nameInput = document.getElementById('profile-name-input') as HTMLInputElement | null;
    const descInput = document.getElementById('profile-desc-input') as HTMLTextAreaElement | null;
    const copyCheckbox = document.getElementById('profile-copy-active') as HTMLInputElement | null;

    const name = nameInput?.value.trim() || '';
    const description = descInput?.value.trim() || '';
    if (!name) return;

    const explicitMods = this.getSelectedModsFromChecklist();

    try {
      if (this.editingProfileId === null) {
        const data = await invoke<ProfilesData>('create_profile', {
          name,
          description,
          copyActive: copyCheckbox ? copyCheckbox.checked : true,
          enabledMods: explicitMods,
        });
        this.profilesData = data;
      } else {
        const editedId = this.editingProfileId;
        const wasActive = this.profilesData?.active_profile_id === editedId;
        const data = await invoke<ProfilesData>('update_profile', {
          profileId: editedId,
          name,
          description,
          enabledMods: explicitMods,
        });
        this.profilesData = data;
        if (wasActive && explicitMods !== null && this.onProfileModsChanged) {
          await this.onProfileModsChanged();
        }
      }

      this.closeModal();
      this.renderProfiles();
    } catch (error) {
      console.error('Error saving profile:', error);
    }
  }

  async activateProfile(profileId: string) {
    try {
      const data = await invoke<ProfilesData>('activate_profile', { profileId });
      this.profilesData = data;
      this.renderProfiles();

      if (this.onProfileModsChanged) {
        await this.onProfileModsChanged();
      }
    } catch (error) {
      console.error('Error activating profile:', error);
    }
  }

  async duplicateProfile(profileId: string) {
    try {
      const data = await invoke<ProfilesData>('duplicate_profile', {
        profileId,
        copySuffix: this.t('profiles.copy_suffix'),
      });
      this.profilesData = data;
      this.renderProfiles();
    } catch (error) {
      console.error('Error duplicating profile:', error);
    }
  }

  async deleteProfile(profile: ModProfile) {
    const confirmed = confirm(`"${profile.name}" ${this.t('profiles.confirm_delete')}`);
    if (!confirmed) return;

    try {
      const data = await invoke<ProfilesData>('delete_profile', {
        profileId: profile.id,
      });
      this.profilesData = data;
      this.renderProfiles();
    } catch (error) {
      console.error('Error deleting profile:', error);
    }
  }
}
