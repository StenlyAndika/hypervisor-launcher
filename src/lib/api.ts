// Typed wrappers over the Rust commands in src-tauri/src/commands.rs
import { invoke } from '@tauri-apps/api/core';
import type { KvcResult, LauncherApp, Settings, SystemState } from './types';

export const api = {
	listApps: () => invoke<LauncherApp[]>('list_apps'),
	runningStates: () => invoke<[number, boolean][]>('running_states'),
	systemState: () => invoke<SystemState>('system_state'),
	getSettings: () => invoke<Settings>('get_settings'),
	saveSettings: (settings: Settings) => invoke<void>('save_settings', { settings }),
	saveApp: (entry: Partial<LauncherApp> & { id?: number }) => invoke<LauncherApp[]>('save_app', { entry }),
	deleteApp: (id: number) => invoke<LauncherApp[]>('delete_app', { id }),
	stop: (id: number) => invoke<'closed' | 'killed'>('stop_app', { id }),
	launch: (id: number) => invoke<{ pid: number; dseOff: boolean; ok: boolean }>('launch_app', { id }),
	restoreDse: () => invoke<KvcResult>('restore_dse')
};
