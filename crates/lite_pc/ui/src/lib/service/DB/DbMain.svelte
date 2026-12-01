<script lang='ts'>
	import {dbStep} from '$lib/models/DataBase/DbManager.svelte';
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
	import type {DatabaseStep} from '$lib/models/rustModels/DatabaseStep';
	import {t} from '$lib/models/Lang';
	

	function goToLoading() {
		const nextStep: DatabaseStep = {Loading: {text: "Loading"}};
		dbStep.step = nextStep;
	}

	function closeReport() {
		const nextStep: DatabaseStep = {Loading: {text: "Loading"}};
		dbStep.step = nextStep;
		pageManager.Page = null;
	}

</script>

<section class='w-100'>
	<span class='x-selft-c'>
		{dbStep.currentText}
	</span>
</section>

<svelte:component this={dbStep.getPage}/>


