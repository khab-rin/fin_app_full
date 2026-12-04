<script lang='ts'>
    import {onMount} from 'svelte';
    import {currentMchdStep} from '$lib/models/Mchd/mchdManager.svelte';
	import {t} from "$lib/models/Lang";
    import type {HomeMchdPower} from '$lib/models/rustModels/HomeMchdPower';
    import {MchdStepType} from '$lib/models/Mchd/MchdValues';
	import type { MchdStep } from '$lib/models/rustModels/MchdStep';
	import {pageManager} from "$lib/models/MainManager/MainManager.svelte";

    let homePowers:HomeMchdPower[] = [];
    let fnsPowers:HomeMchdPower[] = [];
    let btbPowers:HomeMchdPower[] = [];

    onMount(async() => {
        if (MchdStepType.ShowPowers in currentMchdStep.step) {
            homePowers = currentMchdStep.step.ShowPowers.home;
            fnsPowers = currentMchdStep.step.ShowPowers.fns;
            btbPowers = currentMchdStep.step.ShowPowers.btb;
        } else {
            console.error("Ощибка логики менеджера мчд на странице ShowPowers");
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
            currentMchdStep.step = nextStep;
        }
    });
</script>


<div class="w-100">
	<p class="x-self-c x-cont-c with-info">
		{t('Mch_ShoPow_0')}
	</p>
</div>


{#each homePowers as power (power)}
	<div class="w-100">
		<span class="x-cont-l">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_1')}
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_2')}
			{/await}
		</span>
		
	</div>
{/each}

<div class="w-100">
	<p class="x-self-c x-cont-c with-info">
		{t('Mch_ShoPow_3')}
	</p>
</div>


{#each btbPowers as power (power)}
	<div class="w-100">
		<span class="x-cont-l">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_4')}
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_5')}
			{/await}
		</span>
		
	</div>
{/each}

<div class="w-100">
	<p class="x-self-c x-cont-c with-info">
		{t('Mch_ShoPow_6')}
	</p>
</div>


{#each fnsPowers as power (power)}
	<div class="w-100">
		<span class="x-cont-l">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_7')}
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_8')}
			{/await}
		</span>
		
	</div>
{/each}


