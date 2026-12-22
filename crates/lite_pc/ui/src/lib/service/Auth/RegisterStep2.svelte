<script lang='ts'>
    import {open as openFileDialog} from '@tauri-apps/plugin-dialog';
    import {invoke} from '@tauri-apps/api/core';
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
    import {currAuthStep} from '$lib/models/Auth/AuthStep.svelte';

    import type {AuthStep} from '$lib/models/rustModels/AuthStep';
    import type {RegFilesPathData} from '$lib/models/rustModels/RegFilesPathData';
	import {t} from "$lib/models/Lang";

    let isPushedRegister = $state(false);
    let isLoadJsonFile = $state(false);
    let isLoadSignFile = $state(false);

    let jsonFilePath = $state('');
    let signFilePath = $state('');

	let isDemo = $state(false);

	let IsDataReady = $derived(
        jsonFilePath.length != 0 &&
       ( signFilePath.length != 0 || isDemo)
    );

    async function getJsonFilePath() {
        if (isLoadJsonFile) return;
        isLoadJsonFile = true;
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: t('Aut_RegSte1Suc_6'), // Выберите ранее созданный json файл регистрации | Select the previously created registration JSON file
                filters: [{name: t('Aut_RegSte1Suc_7'), extensions: ['json']}] // документ json | JSON document
            });

            if (selected) {
                if (typeof selected === 'string') {
                    jsonFilePath = selected
                } else {
                    isLoadJsonFile = false;
                }
            } else {
                isLoadJsonFile = false;
            }

        } catch (err) {
            console.error("GET FILE PATH FAILED, ERROR = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isLoadJsonFile = false;
            currAuthStep.step = nextStep;
        }
    }

    async function getSignFilePath() {
        if (isLoadSignFile) return;
        isLoadSignFile = true;
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: t('Aut_RegSte1Suc_8'), // Выберите отсоединенный файл подписи | Select detached signature file
                filters: [{name: t('Aut_RegSte1Suc_9'), extensions: ['sig', 'p7s']}] // документ подписи | Signature document
            });

            if (selected) {
                if (typeof selected === 'string') {
                    signFilePath = selected
                } else {
                    isLoadSignFile = false;
                }
            } else {
                isLoadSignFile = false;
            }

        } catch (err) {
            console.error("GET FILE PATH FAILED, ERROR = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isLoadSignFile = false;
            currAuthStep.step = nextStep;
        }
    }

    async function register() {
        if (isPushedRegister) return;
        isPushedRegister = true;
        let data: RegFilesPathData = {
			isDemo: isDemo,
            jsonPath: jsonFilePath,
            signPath: signFilePath
        };
        try {
            const nextStep: AuthStep = await invoke<AuthStep>("cmd_register_step2", {
                data: data
            });
			pageManager.compName = await invoke<string>('cmd_get_comp_name', {});
            isPushedRegister = false;
            currAuthStep.step = nextStep;
        } catch (err) {
            console.error("cmd_register FAILED, ERROR = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isPushedRegister = false;
            currAuthStep.step = nextStep;
        }
    }

</script>



<section class="w-40 x-self-l">
    <div class='w-v100'>
        <label class="label-close" for="AuthStep2jsonFilePath">
            {t('Aut_RegSte2_0')} <!-- Загрузите путь до json файла | Load path to json file -->
			<span class='input-tool' data-input-tool={t('Aut_RegSte2_6')}>?</span> <!-- Выберите один из двух JSON файлов регистрации | Select one of two registration JSON files -->
        </label>
        <input
            type="text"
            id="AuthStep2jsonFilePath"
            value={jsonFilePath}
            class="input-gr"
			disabled={true}
        />
        <button
            type="button"
            id="AuthStep2xmlFileButton"
            class="but-gr"
            onclick={getJsonFilePath}
            disabled={isLoadJsonFile}
			
        >
			<span class="x-self-c">
				{t('Aut_RegSte2_1')} <!-- Загрузите json файл | Load json file -->
			</span>
            
        </button>

    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v100'>
        <label class="label-close" for="AuthStep2signFilePath">
            {t('Aut_RegSte2_2')} <!-- Загрузите путь до файла ЭЦП | Load path to EDS file -->
			<span class='input-tool' data-input-tool={t('Aut_RegSte2_7')}>?</span> <!-- Выберите один из двух файлов ЭЦП | Select one of two EDS files -->
        </label>
  
        <input
            type="text"
            id="AuthStep2signFilePath"
            value={signFilePath}
            class="input-gr"
			disabled={true}
        />
        <button
            type="button"
            id="AuthStep2sigFileButton"
            class="but-gr"
            onclick={getSignFilePath}
            disabled={isLoadSignFile}
        >
			<span class="x-self-c">
				{t('Aut_RegSte2_3')} <!-- Загрузите файл подписи | Load signature file -->
			</span> 
        </button>

    </div>
</section>

<section class='w-40 x-self-l'>
	<div class='w-v100'>
        <label class="label-close" for="AuthStep2IsDemo">
            {t('Aut_RegSte2_8')}
			<span class='input-tool' data-input-tool={t('Aut_RegSte2_9')}>?</span>
        </label>
		
		<div class="w-100 y-ce">
			<input
				type="checkbox"
				class="w-v5"
				bind:checked={isDemo}
			>
			<button
				type="button"
				id="AuthStep2IsDemo"
				class="but-gr"
				onclick={()=>{isDemo = !isDemo}}
				style={isDemo 
					? "background-color: #15803d !important; border-color: #166534 !important; color: #ffffff !important;" 
					: ""
				}
			>
				<span class="x-self-c">
					{#if isDemo}
						{t("Aut_RegSte2_10")}
					{:else}
						{t("Aut_RegSte2_11")}
					{/if}
				</span> 
			</button>
		</div>
    </div>
</section>


<section class='w-40 x-self-l'>
	<div class='w-v100'>
		<button
			type="button"
			id='AuthButRegister'
			class='but-gr'
			disabled={isPushedRegister || !IsDataReady}
			onclick={register}

		>
			{#if isPushedRegister}
				<span class='loading-content'>
					<span class='loading-spinner'></span>
					{t('Aut_RegSte2_4')} <!-- Регистрация | Registration -->
				</span>
			{:else}
				<span class='x-self-c'>{t('Aut_RegSte2_5')}</span> <!-- Отправить файлы на регистрацию | Send files for registration -->
			{/if}
			
		</button>
	</div>
</section>

