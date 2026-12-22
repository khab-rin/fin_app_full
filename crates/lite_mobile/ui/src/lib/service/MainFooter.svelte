<script lang='ts'>
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
	import {t} from "$lib/models/Lang";
</script>




<div class="w-v25">
	<button 
		class="but-footer"
		onclick={pageManager.Page = null}
		disabled={pageManager.totalOff}
	>
		<span class="bar-icon">🏠</span>
		<span class="bar-label">{t('MaiFoo_0')}</span> <!-- Главная | Home -->
	</button>
</div>

<div class="w-v25">
	<button 
		class="but-footer"
		onclick={()=>pageManager.toggleLang()}
	>
		<span class="bar-icon">📊</span>
		{#if pageManager.lang == "En"}
			<span class="bar-label>">{t('MaiFoo_1')}</span> <!-- Русский | Русский -->
		{:else}
			<span class="bar-label>">{t('MaiFoo_2')}</span> <!-- English | English -->
		{/if}
	</button>
</div>

<div class="w-v25">
	<button class="but-footer"
		onclick={pageManager.Page = null}
	>
		<span class="bar-icon">📅</span>
		<span class="bar-label">{t('MaiFoo_3')}</span> <!-- Календарь | Calendar -->
	</button>
</div>

<div class="w-v25">
	<button class="but-footer"
	>
	<span class="bar-icon">❓</span>
	<span class="bar-label">{t('MaiFoo_4')}</span> <!-- Справка | Help -->
	</button>
</div>

