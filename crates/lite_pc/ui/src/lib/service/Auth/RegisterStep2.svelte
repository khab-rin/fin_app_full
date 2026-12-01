<script lang='ts'>
    import {open as openFileDialog} from '@tauri-apps/plugin-dialog';
    import {invoke} from '@tauri-apps/api/core';
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
    import {currAuthStep} from '$lib/models/Auth/AuthStep.svelte';

	import {t} from '$lib/models/Lang';

    import type {AuthStep} from '$lib/models/rustModels/AuthStep';
    import type {RegFilesPathData} from '$lib/models/rustModels/RegFilesPathData';


    let isPushedRegister = $state(false);
    let isLoadJsonFile = $state(false);
    let isLoadSignFile = $state(false);

    let jsonFilePath = $state('');
    let signFilePath = $state('');

    let IsDataReady = $derived(
        jsonFilePath.length == 0 ||
        signFilePath.length == 0
    );


    async function getJsonFilePath() {
        if (isLoadJsonFile) return;
        isLoadJsonFile = true;
        try {
            const selected = await openFileDialog({
                multiple: false,
                directory: false,
                title: "Выберите ранее созданный json файл регистрации",
                filters: [{name: 'документ json', extensions: ['json']}]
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
                title: "Выберите отсоединенный файл подписи",
                filters: [{name: 'документ подписи', extensions: ['sig', 'p7s']}]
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
            {t('Aut_RegSte2_0')}
			<span class='input-tool' data-input-tool={t('Aut_RegSte2_6')}>?</span>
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
				{t('Aut_RegSte2_1')}
			</span>
            
        </button>

    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v100'>
        <label class="label-close" for="AuthStep2signFilePath">
            {t('Aut_RegSte2_2')}
			<span class='input-tool' data-input-tool={t('Aut_RegSte2_7')}>?</span>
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
				{t('Aut_RegSte2_3')}
			</span> 
        </button>

    </div>
</section>

<section class='w-40 x-self-l'>
	<div class='w-v100'>
		<button
			type="button"
			id='AuthButRegister'
			class='but-gr'
			disabled={isPushedRegister || IsDataReady}
			onclick={register}

		>
			{#if isPushedRegister}
				<span class='loading-content'>
					<span class='loading-spinner'></span>
					{t('Aut_RegSte2_4')}
				</span>
			{:else}
				<span class='x-self-c'>{t('Aut_RegSte2_5')}</span>
			{/if}
			
		</button>
	</div>
</section>

