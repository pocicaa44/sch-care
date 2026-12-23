<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import { roleLabel } from '$lib/format';
	import type { Appearance } from '$lib/types';
	import Icon, { type IconName } from './Icon.svelte';

	let { children }: { children: Snippet } = $props();

	let collapsed = $state(false);
	let mobileOpen = $state(false);
	let loggingOut = $state(false);

	interface NavItem {
		label: string;
		href: string;
		icon: IconName;
		badge?: number;
	}

	interface NavGroup {
		heading: string;
		items: NavItem[];
	}

	const groups = $derived.by((): NavGroup[] => {
		const role = appState.user?.role;
		const unread = appState.unreadNotifications;
		if (role === 'student') {
			return [
				{
					heading: 'Laporan',
					items: [
						{ label: 'Feed Publik', href: '/app/feed', icon: 'feed' },
						{ label: 'Laporan Saya', href: '/app/laporan', icon: 'report' },
						{ label: 'Buat Laporan', href: '/app/laporan/baru', icon: 'plus' }
					]
				},
				{
					heading: 'Akun',
					items: [
						{ label: 'Notifikasi', href: '/app/notifikasi', icon: 'bell', badge: unread },
						{ label: 'FAQ & Panduan', href: '/app/panduan', icon: 'book' },
						{ label: 'Ganti Password', href: '/ganti-password', icon: 'key' }
					]
				}
			];
		}

		const adminGroups: NavGroup[] = [
			{
				heading: 'Operasional',
				items: [
					{ label: 'Dashboard', href: '/app/admin', icon: 'dashboard' },
					{ label: 'Antrian Laporan', href: '/app/admin/laporan', icon: 'queue' },
					{ label: 'Feed Publik', href: '/app/feed', icon: 'feed' }
				]
			}
		];

		if (role === 'superadmin') {
			adminGroups.push({
				heading: 'Sistem',
				items: [
					{ label: 'Ringkasan Sistem', href: '/app/superadmin', icon: 'shield' },
					{ label: 'Pengguna', href: '/app/superadmin/pengguna', icon: 'users' },
					{ label: 'Kategori & Lokasi', href: '/app/superadmin/master', icon: 'layers' },
					{ label: 'Pengaturan', href: '/app/superadmin/pengaturan', icon: 'settings' },
					{ label: 'Kelola Panduan', href: '/app/superadmin/panduan', icon: 'book' },
					{ label: 'Audit & Riwayat', href: '/app/superadmin/audit', icon: 'audit' },
					{ label: 'Status Backup', href: '/app/superadmin/backup', icon: 'backup' }
				]
			});
		}

		adminGroups.push({
			heading: 'Akun',
			items: [
				{ label: 'Notifikasi', href: '/app/notifikasi', icon: 'bell', badge: unread },
				{ label: 'FAQ & Panduan', href: '/app/panduan', icon: 'book' },
				{ label: 'Ganti Password', href: '/ganti-password', icon: 'key' }
			]
		});

		return adminGroups;
	});

	function isActive(href: string): boolean {
		const path = page.url.pathname;
		if (href === '/app/admin' || href === '/app/superadmin') return path === href;
		if (href === '/app/laporan') return path === '/app/laporan';
		return path === href || path.startsWith(`${href}/`);
	}

	async function handleLogout() {
		loggingOut = true;
		try {
			await apiFetch('/api/v1/auth/logout', { method: 'POST' });
		} catch {
			// Still clear local state on logout attempt.
		} finally {
			appState.clearAuth();
			loggingOut = false;
			await goto('/');
		}
	}

	function cycleAppearance() {
		const order: Appearance[] = ['light', 'dark', 'system'];
		const next = order[(order.indexOf(appState.appearance) + 1) % order.length];
		appState.setAppearance(next);
	}

	const themeMeta = $derived.by((): { icon: IconName; label: string } => {
		if (appState.appearance === 'dark') return { icon: 'moon', label: 'Tema: Gelap' };
		if (appState.appearance === 'light') return { icon: 'sun', label: 'Tema: Terang' };
		return { icon: 'monitor', label: 'Tema: Sistem' };
	});

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && mobileOpen) mobileOpen = false;
	}
</script>

<svelte:window onkeydown={onKeydown} />

<a
	href="#main-content"
	class="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-50 focus:rounded-lg focus:px-4 focus:py-2"
	style="background-color: var(--color-primary); color: var(--color-on-primary);"
>
	Lewati ke konten utama
</a>

<div class="flex min-h-dvh w-full">
	<!-- Desktop persistent sidebar -->
	<aside
		class="sticky top-0 hidden h-dvh shrink-0 flex-col border-r lg:flex"
		style="
			width: {collapsed ? 'var(--sidebar-w-collapsed)' : 'var(--sidebar-w)'};
			background-color: var(--color-surface);
			border-color: var(--color-border);
			transition: width 160ms ease;
		"
		aria-label="Navigasi utama"
	>
		<div
			class="flex items-center justify-between border-b px-3"
			style="height: var(--header-h); border-color: var(--color-border);"
		>
			<a
				href={appState.user?.role === 'student' ? '/app/feed' : '/app/admin'}
				class="flex min-w-0 items-center gap-2.5"
				aria-label={appState.branding.app_name}
			>
				<span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border bg-white p-1" style="border-color: var(--color-border);">
					<img src="/logo.png" alt="Logo SCH Care" width="28" height="28" class="h-7 w-7 object-contain" />
				</span>
				{#if !collapsed}
					<div class="min-w-0">
						<span class="block truncate text-sm font-semibold" style="color: var(--color-text-primary);">
							{appState.branding.app_name}
						</span>
						<span class="block truncate text-xs" style="color: var(--color-text-secondary);">
							{roleLabel(appState.user?.role ?? 'student')}
						</span>
					</div>
				{/if}
			</a>
			<button
				type="button"
				onclick={() => (collapsed = !collapsed)}
				aria-expanded={!collapsed}
				aria-label={collapsed ? 'Perluas sidebar' : 'Ringkas sidebar'}
				class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg"
				style="color: var(--color-text-secondary);"
			>
				<Icon name="panel-left" size={18} />
			</button>
		</div>

		<nav class="flex-1 overflow-y-auto px-2.5 py-4" aria-label="Menu aplikasi">
			{#each groups as group (group.heading)}
				<div class="mb-5">
					{#if !collapsed}
						<p class="mb-1.5 px-2.5 text-xs font-semibold" style="color: var(--color-text-secondary);">
							{group.heading}
						</p>
					{/if}
					<ul class="space-y-1">
						{#each group.items as item (item.href)}
							<li>
								<a
									href={item.href}
									title={collapsed ? item.label : undefined}
									aria-label={item.label}
									aria-current={isActive(item.href) ? 'page' : undefined}
									class="flex min-h-[44px] items-center gap-3 rounded-lg px-2.5 text-sm transition-colors"
									style="
										background-color: {isActive(item.href) ? 'var(--color-primary-soft)' : 'transparent'};
										color: {isActive(item.href) ? 'var(--color-primary-ink)' : 'var(--color-text-secondary)'};
										font-weight: {isActive(item.href) ? '600' : '500'};
										justify-content: {collapsed ? 'center' : 'flex-start'};
									"
								>
									<span class="shrink-0"><Icon name={item.icon} size={18} /></span>
									{#if !collapsed}
										<span class="min-w-0 flex-1 truncate">{item.label}</span>
										{#if item.badge && item.badge > 0}
											<span
												class="rounded px-1.5 py-0.5 text-xs font-semibold tabular-nums"
												style="background-color: var(--color-danger-solid); color: #FFFFFF;"
											>
												{item.badge}
											</span>
										{/if}
									{/if}
								</a>
							</li>
						{/each}
					</ul>
				</div>
			{/each}
		</nav>

		<div class="border-t p-2.5" style="border-color: var(--color-border);">
			{#if !collapsed && appState.user}
				<div class="mb-2 px-2.5 py-1.5">
					<p class="truncate text-sm font-medium" style="color: var(--color-text-primary);">
						{appState.user.name}
					</p>
					<p class="truncate text-xs" style="color: var(--color-text-secondary);">
						@{appState.user.username}
					</p>
				</div>
			{/if}
			<button
				type="button"
				onclick={handleLogout}
				disabled={loggingOut}
				aria-label="Keluar"
				title={collapsed ? 'Keluar' : undefined}
				class="btn-ghost w-full"
				style="justify-content: {collapsed ? 'center' : 'flex-start'};"
			>
				<Icon name="logout" size={18} />
				{#if !collapsed}<span>{loggingOut ? 'Keluar...' : 'Keluar'}</span>{/if}
			</button>
		</div>
	</aside>

	<!-- Mobile navigation drawer -->
	{#if mobileOpen}
		<div class="fixed inset-0 z-50 flex lg:hidden" role="dialog" aria-modal="true" aria-label="Menu navigasi">
			<button
				type="button"
				class="fixed inset-0"
				style="background-color: var(--color-scrim);"
				aria-label="Tutup menu navigasi"
				onclick={() => (mobileOpen = false)}
			></button>
			<div
				class="relative z-10 flex h-full w-72 max-w-[85vw] flex-col border-r"
				style="background-color: var(--color-surface); border-color: var(--color-border);"
			>
				<div
					class="flex items-center justify-between border-b px-4"
					style="height: var(--header-h); border-color: var(--color-border);"
				>
					<div class="flex items-center gap-2.5">
						<span class="inline-flex h-8 w-8 items-center justify-center rounded-lg border bg-white p-1" style="border-color: var(--color-border);">
							<img src="/logo.png" alt="Logo SCH Care" width="24" height="24" class="h-6 w-6 object-contain" />
						</span>
						<span class="text-sm font-semibold" style="color: var(--color-text-primary);">
							{appState.branding.app_name}
						</span>
					</div>
					<button
						type="button"
						onclick={() => (mobileOpen = false)}
						aria-label="Tutup menu"
						class="inline-flex h-11 w-11 items-center justify-center rounded-lg"
						style="color: var(--color-text-secondary);"
					>
						<Icon name="x" size={20} />
					</button>
				</div>
				<nav class="flex-1 overflow-y-auto px-3 py-4">
					{#each groups as group (group.heading)}
						<div class="mb-5">
							<p class="mb-1.5 px-3 text-xs font-semibold" style="color: var(--color-text-secondary);">
								{group.heading}
							</p>
							<ul class="space-y-1">
								{#each group.items as item (item.href)}
									<li>
										<a
											href={item.href}
											onclick={() => (mobileOpen = false)}
											aria-current={isActive(item.href) ? 'page' : undefined}
											class="flex min-h-[44px] items-center gap-3 rounded-lg px-3 text-sm"
											style="
												background-color: {isActive(item.href) ? 'var(--color-primary-soft)' : 'transparent'};
												color: {isActive(item.href) ? 'var(--color-primary-ink)' : 'var(--color-text-primary)'};
												font-weight: {isActive(item.href) ? '600' : '500'};
											"
										>
											<Icon name={item.icon} size={18} />
											<span class="flex-1">{item.label}</span>
											{#if item.badge && item.badge > 0}
												<span
													class="rounded px-1.5 py-0.5 text-xs font-semibold tabular-nums"
													style="background-color: var(--color-danger-solid); color: #FFFFFF;"
												>
													{item.badge}
												</span>
											{/if}
										</a>
									</li>
								{/each}
							</ul>
						</div>
					{/each}
				</nav>
				<div class="border-t p-3" style="border-color: var(--color-border);">
					<button type="button" onclick={handleLogout} disabled={loggingOut} class="btn-outline w-full">
						<Icon name="logout" size={18} />
						<span>{loggingOut ? 'Keluar...' : 'Keluar'}</span>
					</button>
				</div>
			</div>
		</div>
	{/if}

	<!-- Main column -->
	<div class="flex min-w-0 flex-1 flex-col">
		<header
			class="sticky top-0 z-30 flex items-center justify-between border-b px-4 lg:px-8"
			style="
				height: var(--header-h);
				background-color: var(--color-surface);
				border-color: var(--color-border);
			"
		>
			<div class="flex min-w-0 items-center gap-2">
				<button
					type="button"
					onclick={() => (mobileOpen = true)}
					aria-label="Buka menu navigasi"
					class="inline-flex h-11 items-center gap-2 rounded-lg px-2 text-sm font-medium lg:hidden"
					style="color: var(--color-text-primary);"
				>
					<Icon name="menu" size={20} />
					<span>Menu</span>
				</button>
				<p class="hidden truncate text-sm font-medium lg:block" style="color: var(--color-text-secondary);">
					{appState.branding.school_name}
				</p>
			</div>

			<div class="flex items-center gap-1.5">
				<button
					type="button"
					onclick={cycleAppearance}
					aria-label="{themeMeta.label}. Klik untuk mengganti mode tampilan."
					title={themeMeta.label}
					class="btn-ghost"
				>
					<Icon name={themeMeta.icon} size={18} />
					<span class="hidden sm:inline text-xs">{themeMeta.label}</span>
				</button>
				<a
					href="/app/notifikasi"
					aria-label="Notifikasi ({appState.unreadNotifications} belum dibaca)"
					class="relative inline-flex h-11 w-11 items-center justify-center rounded-lg"
					style="color: var(--color-text-primary);"
				>
					<Icon name="bell" size={18} />
					{#if appState.unreadNotifications > 0}
						<span
							class="absolute right-1.5 top-1.5 inline-flex min-w-[18px] items-center justify-center rounded px-1 text-[11px] font-semibold leading-[18px] tabular-nums"
							style="background-color: var(--color-danger-solid); color: #FFFFFF;"
						>
							{appState.unreadNotifications > 99 ? '99+' : appState.unreadNotifications}
						</span>
					{/if}
				</a>
			</div>
		</header>

		<main id="main-content" class="w-full flex-1 px-4 py-6 sm:px-6 lg:px-8 lg:py-7">
			{@render children()}
		</main>
	</div>
</div>
