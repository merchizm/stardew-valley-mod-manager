import { invoke } from "@tauri-apps/api/core";

// Game Actions
export async function startGame(): Promise<void> {
  try {
    const result = await invoke<boolean>('start_game');
    console.log('Game started:', result);
  } catch (error) {
    console.error('Error starting game:', error);
  }
}

export async function startVanillaGame(): Promise<void> {
  try {
    const result = await invoke<boolean>('start_vanilla_game');
    console.log('Vanilla game started:', result);
  } catch (error) {
    console.error('Error starting vanilla game:', error);
  }
}

export async function openFolder(folderType: string): Promise<void> {
  try {
    await invoke<boolean>('open_folder', { folderType });
  } catch (error) {
    console.error('Error opening folder:', error);
  }
}