<script lang='ts'>
	import {dbStep} from '$lib/models/DataBase/DbManager.svelte';
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
	import type {DatabaseStep} from '$lib/models/rustModels/DatabaseStep';
	import {t} from "$lib/models/Lang";
	
	const CurrentPage = $derived(dbStep.getPage);
	

	function closeDataBase() {
		const nextStep: DatabaseStep = {Loading: {text: "Loading"}};
		dbStep.step = nextStep;
		pageManager.Page = null;
	}

</script>

<section class="w-100">
	<span class="x-selft-c">
		{dbStep.currentText}
	</span>
</section>

{#if CurrentPage}
	<CurrentPage />
{/if}


<section class="w-100">
	<button
		type="button"
		class="but-bl"
		onclick={closeDataBase}
		>
		<span>
			{t('DB_DbMai_0')} <!-- Основное меню | Main menu -->
		</span>
	</button>
</section>

