<script lang="ts">
	import '$lib/style/global.css';
	import {nulls} from '$lib/rules/nulls.svelte';
	import { onMount } from 'svelte';

	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
	import {t} from "$lib/models/Lang";

	let { children } = $props();
	
	async function logOut() {
		await pageManager.logOut();
	}

	onMount(async() =>{
		await nulls.init()
	})


</script>



<header>
	
	<div class="w-100">
		<div class="w-v90">
			<span>{pageManager.compName}</span>
		</div>

		<div class="w-v5 x-ce">
			<button
				class="but-header" 
				onclick={()=>pageManager.toggleLang()}
				disabled={false}
			>
				{#if pageManager.lang=="Ru"}
					<span class="x-self-c">
						{t('LayOut_Page_8')}
					</span>
				{:else}
					<span class="x-self-c">
						{t('LayOut_Page_9')}
					</span>
				{/if}
			</button>
		</div>

		<div class="w-v5 x-ce">
			<button 
				class="but-header" 
				onclick={logOut}
				disabled={pageManager.totalOff}> 
					{t('LayOut_Page_10')}
			</button>
		</div>

	</div>
	
</header>


<aside>
	{@render children()}
</aside>

<main>
	{#key pageManager.Page}
		{#if pageManager.getPage}
			{@const CurrentPage = pageManager.getPage}
			<CurrentPage />
		{/if}
	{/key}
</main>

<footer>
	<span>footer</span>
</footer>

