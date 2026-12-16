// Single rune store: launchers, live log, system state, pipeline progress.
import { listen } from '@tauri-apps/api/event';
import { api } from './api';
import type { LaunchStatus, LauncherApp, LogLevel, LogLine, Settings, SystemState } from './types';

class AppStore {
	apps = $state<LauncherApp[]>([]);
	log = $state<LogLine[]>([]);
	system = $state<SystemState | null>(null);
	settings = $state<Settings | null>(null);
	status = $state<LaunchStatus>({ busy: false, step: 0, steps: 5, label: '' });
	ready = $state(false);
	/** Bumped whenever a launch starts, so the log panel can scroll into view. */
	launchCount = $state(0);

	private unlisten: Array<() => void> = [];
	private poll?: ReturnType<typeof setInterval>;

	async init() {
		await this.refreshAll();
		this.unlisten.push(
			await listen<{ level: LogLevel; msg: string }>('log-line', (e) => {
				this.pushLog(e.payload.level, e.payload.msg);
			})
		);
		this.unlisten.push(
			await listen<LaunchStatus>('launch-status', (e) => {
				this.status = e.payload;
			})
		);
		this.ready = true;
		this.startRunningPoll();
	}

	/**
	 * Games start and exit outside our control, so poll the process list instead
	 * of trusting the launch result. 2 s is cheap (one tasklist call) and only
	 * mutates the `running` field, so nothing else re-renders.
	 */
	private startRunningPoll() {
		this.stopRunningPoll();
		this.poll = setInterval(() => void this.pollRunning(), 2000);
	}

	private stopRunningPoll() {
		if (this.poll) clearInterval(this.poll);
		this.poll = undefined;
	}

	private async pollRunning() {
		if (this.apps.length === 0 || document.hidden) return;
		try {
			const states = await api.runningStates();
			const byId = new Map(states);
			let changed = false;
			for (const app of this.apps) {
				const now = byId.get(app.id) ?? false;
				if (app.running !== now) {
					app.running = now;
					changed = true;
				}
			}
			if (changed) this.apps = [...this.apps];
		} catch {
			// process list unavailable (elevation race) - try again next tick
		}
	}

	dispose() {
		this.stopRunningPoll();
		this.unlisten.forEach((f) => f());
		this.unlisten = [];
	}

	pushLog(level: LogLevel, msg: string) {
		const time = new Date().toLocaleTimeString('en-GB', { hour12: false });
		this.log = [...this.log.slice(-400), { level, msg, time }];
	}

	async refreshAll() {
		this.apps = await api.listApps();
		this.system = await api.systemState();
		this.settings = await api.getSettings();
		this.status = { busy: false, step: 0, steps: 5, label: '' };
	}

	async refreshApps() {
		this.apps = await api.listApps();
	}

	async refreshSystem() {
		this.system = await api.systemState();
	}

	clearLog() {
		this.log = [];
	}

	async launch(id: number) {
		const app = this.apps.find((a) => a.id === id);
		if (!app) return;
		this.launchCount++;
		this.log = [];
		this.status = { ...this.status, busy: true, step: 1, label: 'Starting' };
		try {
			await api.launch(id);
		} catch (e) {
			this.pushLog('error', String(e));
		} finally {
			await this.refreshApps();
			this.status = { ...this.status, busy: false, step: 0, label: '' };
		}
	}

	async stop(id: number) {
		const app = this.apps.find((a) => a.id === id);
		const name = app?.name ?? 'Game';
		try {
			const how = await api.stop(id);
			this.pushLog('ok', `${name} ${how === 'killed' ? 'force-closed' : 'closed'}.`);
		} catch (e) {
			this.pushLog('error', String(e));
		} finally {
			app && (app.running = false);
			await this.pollRunning();
		}
	}

	async saveApp(entry: Partial<LauncherApp>) {
		this.apps = await api.saveApp(entry);
	}

	async deleteApp(id: number) {
		this.apps = await api.deleteApp(id);
	}

	async saveSettings(s: Settings) {
		await api.saveSettings(s);
		this.settings = s;
	}

	async restoreDse() {
		try {
			const r = await api.restoreDse();
			this.pushLog(r.ok ? 'ok' : 'error', r.ok ? 'DSE enabled.' : `kvc dse on failed (exit ${r.code}).`);
		} catch (e) {
			this.pushLog('error', String(e));
		}
	}
}

export const store = new AppStore();
