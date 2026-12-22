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
		if (isLoadXmlFilePushed) {return;}
		isLoadXmlFilePushed = true;
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: t('Mch_LenMch_6'), // Выберите XML файл доверенности | Select power of attorney XML file
                filters: [{name: t('Mch_LenMch_7'), extensions: ['xml']}] // документ xml | XML document
            });

            if (selected && typeof selected === 'string') {
                xmlFilePath = selected
            }
			isLoadXmlFilePushed = false;
        } catch (err) {
            const nextStep: MchdStep = {
				TryLater: {
					text: "ClientServiceError"
				}
			};

			isLoadXmlFilePushed = false;
			currentMchdStep.step = nextStep;
        }
    }

    async function getSigFilePath() {
		if (isLoadSigFilePushed) { return;}
        try {
			const selected = await openFileDialog({
				multiple: false,
				directory: false,
				title: t('Mch_LenMch_8') // Выберите отсоединенный файл подписи | Select detached signature file
			});

			if (selected && typeof selected === 'string') {
				sigFilePath = selected;
			}
			isLoadSigFilePushed = false;
		} catch (err) {
			console.error("GET FILE PATH FAILED, ERROR = ", err);

			const nextStep: MchdStep = {
				TryLater: {
					text: "ClientServiceError"
				}
			};

			isLoadSigFilePushed = false;
			currentMchdStep.step = nextStep;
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
            {t('Mch_LenMch_0')} <!-- Загрузите путь до XML файла доверенности | Upload the path to the power of attorney XML file -->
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
            {t('Mch_LenMch_1')} <!-- Загрузите xml файл | Upload XML file -->
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="sigFileInput">
            {t('Mch_LenMch_2')} <!-- Загрузите путь до файла ЭЦП | Upload the path to the digital signature file -->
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
            {t('Mch_LenMch_3')} <!-- Загрузите файл подписи | Upload signature file -->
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
					{t('Mch_LenMch_4')} <!-- Регистрация подписанной доверенности | Signed power of attorney registration -->
				</span>
			{:else}
				<span class="span-close">{t('Mch_LenMch_5')}</span> <!-- Отправить файлы на регистрацию | Submit files for registration -->
			{/if}
    </button>
</div>