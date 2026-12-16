// Mirrors src-tauri/src/config.rs and commands.rs

export interface LauncherApp {
	id: number;
	name: string;
	path: string;
	exe: string;
	folder: string;
	args: string;
	running: boolean;
	missing: boolean;
	/** PNG data URL extracted from the exe, or '' when unavailable. */
	icon: string;
}

export interface Settings {
	handleMsi: boolean;
	countdownSecs: number;
	kvcTimeoutSecs: number;
	kvcPath: string;
	msiPath: string;
}

export interface SystemState {
	elevated: boolean;
	coreIsolation: number | null;
	coreIsolationLabel: string;
	kvcPath: string;
	kvcFound: boolean;
	msiFound: boolean;
	configPath: string;
	busy: boolean;
}

export interface LaunchStatus {
	busy: boolean;
	step: number;
	steps: number;
	label: string;
}

export type LogLevel = 'info' | 'ok' | 'warn' | 'error' | 'cmd';

export interface LogLine {
	level: LogLevel;
	msg: string;
	time: string;
}

export interface KvcResult {
	ok: boolean;
	code: number;
	timedOut: boolean;
	elapsedMs?: number;
}
