<script lang='ts'>
    import {invoke} from "@tauri-apps/api/core"
	import {t} from "$lib/models/Lang";

    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import {currentMchdStep} from "$lib/models/Mchd/mchdManager.svelte";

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


<div class="w-100">
    <div class="w-v100">
        <button
            type="button"
            class="but-bl"
            onclick={goToBTBMchd}
            disabled={isBTBPushed}
        >
            <span>
                {t('Mch_Loa_0')} <!-- Создать B2B МЧД | Create B2B PoA -->
            </span>
        </button>
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <button
            type="button"
            class="but-bl"
            onclick={goToFnsMchd}
            disabled={isFnsPushed}
        >
            <span>
                {t('Mch_Loa_1')} <!-- Создать МЧД для отчетности | Create PoA for reporting -->
            </span>
        </button>
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <button
            type="button"
            class="but-bl"
            onclick={goToHomeMchd}
            disabled={isHomePushed}
        >
            <span>
                {t('Mch_Loa_2')} <!-- Создать МЧД для работы в системе | Create PoA for system operations -->
            </span>
        </button>
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <button
            type="button"
            class="but-bl"
            onclick={goToLendMchd}
            disabled={isLendPushed}

            >
            <span>
                {t('Mch_Loa_3')} <!-- Отправить подписанный МЧД | Submit signed PoA -->
            </span>
        </button>
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <button
            type="button"
            class="but-bl"
            disabled={isShowPowersPushed}
            onclick={goToShowPowers}
            >
            <span>
                {t('Mch_Loa_4')} <!-- Посмотреть текущие полномочия | View current authorities -->
            </span>
        </button>
    </div>
</div>




    



