<script lang='ts'>
    import {operStep} from '$lib/models/Operation/OperationManager.svelte';
    import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
    import type {OperationStep} from '$lib/models/rustModels/OperationStep';
	import {t} from "$lib/models/Lang";

    function closeOper() {
		const next_step: OperationStep = {Loading:{text: "LoadingInfo"}};
		operStep.step = next_step;
        pageManager.Page = null;
    }

	function goToLoading() {
		const next_step: OperationStep = {Loading:{text: "LoadingInfo"}};
		operStep.step = next_step;
	}
</script>

<div class="w-100">
	<p class="x-cont-c x-self-c with-info">
		{operStep.currentText}
	</p>
</div>


{#if operStep.getPage}
    <svelte:component this={operStep.getPage} />
{:else}
    <p>{t('Ope_OpeMan_0')}</p> <!-- Загрузка или ошибка... | Loading or error... -->
{/if}


<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-pu"
			onclick={goToLoading}
		>
			<span>
				{t('Ope_OpeMan_1')} <!-- Меню операций | Operations menu -->
			</span>
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-pu"
			onclick={closeOper}
			>
			<span>
				{t('Ope_OpeMan_2')} <!-- Основной экран | Main screen -->
			</span>
		</button>
	</div>
</div>
