<script lang='ts'>
    import {onMount} from 'svelte';
    import {currentMchdStep} from '$lib/models/Mchd/mchdManager.svelte';
	import {pageManager} from "$lib/models/MainManager/MainManager.svelte";

	import {t} from "$lib/models/Lang";
    import type {HomeMchdPower} from '$lib/models/rustModels/HomeMchdPower';
    import {MchdStepType} from '$lib/models/Mchd/MchdValues';
	import type { MchdStep } from '$lib/models/rustModels/MchdStep';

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

<section class="w-100">
    <h3 class="t-fill w-g100 x-ce"> {t('Mch_ShoPow_0')} </h3> <!-- Полномочия для доступа к разделам системы | Authorities for accessing system sections -->
</section>


{#each homePowers as power (power)}
	<div class="w-100">
		<span class="w-g100 x-le">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_1')} <!-- Загрузка... | Loading... -->
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_2')} <!-- Ошибка | Error -->
			{/await}
		</span>
		
	</div>
{/each}

<section class="w-100">
    <h3 class="t-fill w-g100 x-ce"> {t('Mch_ShoPow_3')} </h3> <!-- Полномочия для ЭДО с контрагентами | Authorities for EDI with counterparties -->
</section>


{#each btbPowers as power (power)}
	<div class="w-100">
		<span class="w-g100 x-le">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_4')} <!-- Загрузка... | Loading... -->
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_5')} <!-- Ошибка | Error -->
			{/await}
		</span>
		
	</div>
{/each}

<section class="w-100">
    <h3 class="t-fill w-g100 x-ce"> {t('Mch_ShoPow_6')} </h3> <!-- Полномочия для отчетности в ФНС | Authorities for reporting to the Federal Tax Service -->
</section>


{#each fnsPowers as power (power)}
	<div class="w-100">
		<span class="w-g100 x-le">
			{#await currentMchdStep.get_power_info(power)}
				{t('Mch_ShoPow_7')} <!-- Загрузка... | Loading... -->
			{:then info} 
				{#if pageManager.lang === 'Ru'} 
					{info?.code} - {info?.name}
				{:else}
					{info?.code} - {info?.name_en}
				{/if}
			{:catch error}
				{t('Mch_ShoPow_8')} <!-- Ошибка | Error -->
			{/await}
		</span>
		
	</div>
{/each}


