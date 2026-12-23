<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';

	$effect(() => {
		if (!appState.authChecked || !appState.user) return;
		if (appState.user.role === 'student') {
			void goto('/app/feed', { replaceState: true });
		} else {
			void goto('/app/admin', { replaceState: true });
		}
	});
</script>

<StateView mode="loading" title="Mengarahkan ke beranda..." rows={3} />
