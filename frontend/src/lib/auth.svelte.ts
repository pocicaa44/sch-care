import { apiFetch, setCsrfToken } from './api';
import type { Appearance, AuthResponse, BrandingResponse, UserSummary } from './types';

export interface ToastMessage {
	id: number;
	kind: 'success' | 'error' | 'info';
	text: string;
}

let toastSeq = 1;

class AppState {
	user = $state<UserSummary | null>(null);
	branding = $state<BrandingResponse>({
		app_name: 'SCH Care',
		school_name: 'Sekolah',
		upload_max_photos: 5,
		upload_max_file_mb: 5,
		edit_window_hours: 24,
		resolution_confirm_hours: 72
	});
	authChecked = $state(false);
	unreadNotifications = $state(0);
	appearance = $state<Appearance>('system');
	toasts = $state<ToastMessage[]>([]);

	initAppearance() {
		if (typeof window === 'undefined') return;
		const saved = localStorage.getItem('sch_appearance');
		if (saved === 'light' || saved === 'dark' || saved === 'system') {
			this.appearance = saved;
		}
		this.applyTheme();
		const mq = window.matchMedia('(prefers-color-scheme: dark)');
		mq.addEventListener('change', () => {
			if (this.appearance === 'system') {
				this.applyTheme();
			}
		});
	}

	setAppearance(pref: Appearance) {
		this.appearance = pref;
		if (typeof localStorage !== 'undefined') {
			localStorage.setItem('sch_appearance', pref);
		}
		this.applyTheme();
	}

	applyTheme() {
		if (typeof document === 'undefined') return;
		const dark =
			this.appearance === 'dark' ||
			(this.appearance === 'system' &&
				window.matchMedia('(prefers-color-scheme: dark)').matches);
		document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
		const roleAttr =
			this.user && (this.user.role === 'admin' || this.user.role === 'superadmin')
				? 'admin'
				: 'student';
		document.documentElement.setAttribute('data-role', roleAttr);
		if (typeof localStorage !== 'undefined') {
			localStorage.setItem('sch_role', roleAttr);
		}
	}

	async loadBranding() {
		try {
			this.branding = await apiFetch<BrandingResponse>('/api/v1/branding');
		} catch {
			// Retain neutral fallback branding if API temporarily unreachable.
		}
	}

	async checkSession(): Promise<UserSummary | null> {
		try {
			const res = await apiFetch<AuthResponse>('/api/v1/auth/me');
			this.user = res.user;
			setCsrfToken(res.csrf_token);
			this.applyTheme();
			this.authChecked = true;
			if (!res.user.must_change_password) {
				void this.refreshUnread();
			}
			return res.user;
		} catch {
			this.user = null;
			setCsrfToken('');
			this.authChecked = true;
			this.applyTheme();
			return null;
		}
	}

	async refreshUnread() {
		if (!this.user || this.user.must_change_password) return;
		try {
			const res = await apiFetch<{ unread_count: number }>('/api/v1/notifications?limit=1&unread_only=true');
			this.unreadNotifications = res.unread_count;
		} catch {
			// Ignore transient poll error.
		}
	}

	setAuth(res: AuthResponse) {
		this.user = res.user;
		setCsrfToken(res.csrf_token);
		this.authChecked = true;
		this.applyTheme();
	}

	clearAuth() {
		this.user = null;
		setCsrfToken('');
		this.unreadNotifications = 0;
		this.applyTheme();
	}

	pushToast(kind: ToastMessage['kind'], text: string) {
		const id = toastSeq++;
		this.toasts = [...this.toasts.slice(-3), { id, kind, text }];
		if (typeof window !== 'undefined') {
			window.setTimeout(() => this.dismissToast(id), 4500);
		}
	}

	dismissToast(id: number) {
		this.toasts = this.toasts.filter((t) => t.id !== id);
	}
}

export const appState = new AppState();
