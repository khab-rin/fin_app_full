<script lang='ts'>
    import {currentMchdStep} from "$lib/models/Mchd/mchdManager.svelte";
    import {pageManager} from "$lib/models/MainManager/MainManager.svelte";

    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
	import {t} from "$lib/models/Lang";

	function goToLoading() {
		const nextStep: MchdStep = {Loading: {text: "Nothing"}};
        currentMchdStep.step = nextStep;
	}

    function closeMchd() {
        const nextStep: MchdStep = {Loading: {text: "Nothing"}};
        currentMchdStep.step = nextStep;
        pageManager.Page = null;
    }
</script>


<div class="w-100">
	<h4 class="w-g100 x-self-c x-ce t-fill">
		{currentMchdStep.currentText}
	</h4>
</div>



{#if currentMchdStep.getPage}
    <svelte:component this={currentMchdStep.getPage} />
{:else}
    <p>{t('Mch_MchMan_0')}</p> <!-- Загрузка или ошибка... | Loading or error... -->
{/if}


<section class="w-40">

	<button
		type="button"
		class="but-bl"
		onclick={goToLoading}
		>
		<span class="span-fill">
			{t('Mch_MchMan_1')} <!-- Меню доверенностей | Power of attorney menu -->
		</span>
	</button>
</section>

