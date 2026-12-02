<script lang='ts'>
    import {open as openFileDialog} from "@tauri-apps/plugin-dialog";
    import {invoke} from "@tauri-apps/api/core";
	import type { MchdStep } from "$lib/models/rustModels/MchdStep";
	import { currentMchdStep } from "$lib/models/Mchd/mchdManager.svelte";
	import {t} from "$lib/models/Lang";

    let isLoadXmlFilePushed = $state(false);
    let isLoadSigFilePushed = $state(false);
    let isLendMchdPushed = $state(false);

    let xmlFilePath = $state("");
    let sigFilePath = $state("");

    let isDataReady = $derived(xmlFilePath.length == 0 || sigFilePath.length == 0);

    async function getXmlFilePath() {
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: "Выберите XML файл доверенности",
                filters: [{name: 'документ xml', extensions: ['xml']}]
            });

            if (selected && typeof selected === 'string') {
                xmlFilePath = selected
            }
        } catch (err) {
            console.error("Ошибка при выборе файла доверенности:", err);
        }
    }

    async function getSigFilePath() {
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: "Выберите файл доверенности подписи",
                filters: [{name: 'документ подписи', extensions: ['sig', 'p7s']}]
            });

            if (selected && typeof selected === 'string') {
                sigFilePath = selected
            }
        } catch (err) {
            console.error("Ошибка при выборе файла доверенности:", err);
        }
    }

    async function LendMchd() {
        if (isDataReady) { return }
        const data = {
            xmlFilePath: xmlFilePath,
            sigFilePath: sigFilePath
        }
        try {
            isLendMchdPushed = true;
            let nextStep: MchdStep = await invoke<MchdStep> ("cmd_lend_mchd", data);
            isLendMchdPushed = false;
            currentMchdStep.step = nextStep;;
        } catch (err) {
            console.error("Ошибка при отправке данных в cmd_lend_mchd, err = ", err);
            isLendMchdPushed = false;
            let nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
            currentMchdStep.step = nextStep;;
        }
    }

</script>

<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="xmlFileInput">
            {t('Mch_LenMch_0')}
        </label>
        <input
            type="text"
            id="xmlFileInput"
            value={xmlFilePath}
            class="input-gr"
        />
        <button
            type="button"
            id="xmlFileButton"
            class="but-gr"
            onclick={getXmlFilePath}
            disabled={isLoadXmlFilePushed}
            >
            {t('Mch_LenMch_1')}
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="sigFileInput">
            {t('Mch_LenMch_2')}
        </label>
  
        <input
            type="text"
            id="sigFileInput"
            value={sigFilePath}
            class="input-gr"
        />
        <button
            type="button"
            id="sigFileButton"
            class="but-gr"
            onclick={getSigFilePath}
            disabled={isLoadSigFilePushed}
            >
            {t('Mch_LenMch_3')}
        </button>

    </div>
</section>

<div class="w-40">
    <button
        type="button"
        id="lendMchdButton"
        class="but-bl"
        disabled={isLendMchdPushed || isDataReady}
        onclick={LendMchd}
        >
			{#if isLendMchdPushed}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Mch_LenMch_4')}
				</span>
			{:else}
				<span class="span-close">{t('Mch_LenMch_5')}</span>
			{/if}
    </button>
</div>