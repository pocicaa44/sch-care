<script lang="ts">
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import type { FaqGuideItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let items = $state<FaqGuideItem[]>([]);

	async function load() {
		loading = true;
		error = '';
		try {
			items = await apiFetch<FaqGuideItem[]>('/api/v1/faqs');
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat FAQ dan panduan.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		void load();
	});

	const guides = $derived(items.filter((i) => i.kind === 'guide'));
	const faqs = $derived(items.filter((i) => i.kind === 'faq'));
</script>

<svelte:head>
	<title>FAQ &amp; Panduan | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-4xl space-y-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
			FAQ &amp; Panduan Penggunaan
		</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Informasi resmi penggunaan SCH Care sesuai peran Anda.
		</p>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat panduan..." rows={4} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if items.length === 0}
		<StateView
			mode="empty"
			title="Belum ada panduan yang dipublikasikan"
			description="Superadmin dapat menambahkan FAQ dan panduan melalui halaman Kelola Panduan."
		/>
	{:else}
		{#if guides.length > 0}
			<section class="space-y-3">
				<h2 class="text-lg font-semibold" style="color: var(--color-text-primary);">Panduan</h2>
				<div class="space-y-3">
					{#each guides as g (g.id)}
						<article class="card p-5">
							<h3 class="text-[15px] font-semibold" style="color: var(--color-text-primary);">{g.title}</h3>
							<p class="mt-2 whitespace-pre-line text-sm leading-relaxed" style="color: var(--color-text-secondary);">
								{g.content}
							</p>
						</article>
					{/each}
				</div>
			</section>
		{/if}

		{#if faqs.length > 0}
			<section class="space-y-3">
				<h2 class="text-lg font-semibold" style="color: var(--color-text-primary);">Pertanyaan Umum (FAQ)</h2>
				<div class="card divide-y" style="border-color: var(--color-border);">
					{#each faqs as f (f.id)}
						<details class="group p-4">
							<summary class="flex min-h-[44px] items-center justify-between gap-3 text-sm font-semibold" style="color: var(--color-text-primary);">
								<span>{f.title}</span>
								<span class="text-xs font-normal" style="color: var(--color-text-secondary);">Buka/Tutup</span>
							</summary>
							<p class="mt-2 whitespace-pre-line text-sm leading-relaxed" style="color: var(--color-text-secondary);">
								{f.content}
							</p>
						</details>
					{/each}
				</div>
			</section>
		{/if}
	{/if}
</div>
