<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { appState } from '$lib/auth.svelte';
	import AppShell from '$lib/components/AppShell.svelte';
	import StateView from '$lib/components/StateView.svelte';

	let { children }: { children: Snippet } = $props();

	$effect(() => {
		if (!appState.authChecked) return;
		if (!appState.user) {
			void goto('/');
		} else if (appState.user.must_change_password) {
			void goto('/ganti-password');
		}
	});
</script>

{#if !appState.authChecked}
	<div class="mx-auto max-w-5xl p-6">
		<StateView mode="loading" title="Memeriksa sesi login..." rows={5} />
	</div>
{:else if appState.user && !appState.user.must_change_password}
	<AppShell>
		{@render children()}
	</AppShell>
{/if}
