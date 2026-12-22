<script lang='ts'>
    import {invoke} from "@tauri-apps/api/core"

    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import {currentMchdStep} from "$lib/models/Mchd/mchdManager.svelte";
	import {t} from '$lib/models/Lang';

    let isBTBPushed = $state(false);
    let isFnsPushed = $state(false);
    let isHomePushed = $state(false);
    let isLendPushed = $state(false);
    let isShowPowersPushed = $state(false);

    async function goToBTBMchd() {
        isBTBPushed = true;
        const nextStep: MchdStep = {BTBMchd: {text: "BTBMchd"}};
        isBTBPushed = false;
        currentMchdStep.step = nextStep;
    }

    async function goToFnsMchd() {
        isFnsPushed = true;
        const nextStep: MchdStep = {FnsMchd: {text: "FnsMchd"}};
        isFnsPushed = false;
        currentMchdStep.step = nextStep;
    }

    async function goToHomeMchd() {
        isHomePushed = true;
        const nextStep: MchdStep = {HomeMchd: {text: "HomeMchd"}};
        isHomePushed = false;
        currentMchdStep.step = nextStep;
    }


    async function goToLendMchd() {
        isLendPushed = true;
        const nextStep: MchdStep = {LendMchd: { text: "LendMchd"}}
        isLendPushed = false;
        currentMchdStep.step = nextStep;
    }

    async function goToShowPowers() {
        isShowPowersPushed = true;
        try {
            const nextStep = await invoke<MchdStep>("cmd_show_powers", {});
            isShowPowersPushed = false;
            currentMchdStep.step = nextStep;;
        } catch (err) {
            const nextStep: MchdStep = {TryLater:{text: "ClientServiceError"}};
            isShowPowersPushed = false;
            console.error("cmd_show_powers FAILED, err = ", err);
            currentMchdStep.step = nextStep;
        }
    }
</script>


<section class="w-40">
    <div class="w-v100">
        <button
            type="button"
            class="but-gr"
            onclick={goToBTBMchd}
            disabled={isBTBPushed}
        >
            <span class="span-fill">
                {t('Mch_Loa_0')} <!-- Создать B2B МЧД | Create B2B PoA -->
            </span>
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <button
            type="button"
            class="but-gr"
            onclick={goToFnsMchd}
            disabled={isFnsPushed}
        >
            <span class="span-fill">
                {t('Mch_Loa_1')} <!-- Создать МЧД для отчетности | Create PoA for reporting -->
            </span>
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <button
            type="button"
            class="but-gr"
            onclick={goToHomeMchd}
            disabled={isHomePushed}
        >
            <span class="span-fill">
                {t('Mch_Loa_2')} <!-- Создать МЧД для работы в системе | Create PoA for system operations -->
            </span>
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <button
            type="button"
            class="but-gr"
            onclick={goToLendMchd}
            disabled={isLendPushed}

            >
            <span class="span-fill">
                {t('Mch_Loa_3')} <!-- Отправить подписанный МЧД | Submit signed PoA -->
            </span>
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <button
            type="button"
            class="but-gr"
            disabled={isShowPowersPushed}
            onclick={goToShowPowers}
            >
				{#if isShowPowersPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Mch_Loa_4')} <!-- Загрузка... | Loading... -->
					</span>
				{:else}
					<span class="span-fill">
						{t('Mch_Loa_5')} <!-- Посмотреть текущие полномочия | View current authorities -->
					</span>
				{/if}
        </button>
    </div>

</section>



