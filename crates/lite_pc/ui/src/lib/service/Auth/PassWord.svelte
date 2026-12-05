<script lang='ts'>
    import { invoke } from "@tauri-apps/api/core";
    import { currAuthStep } from "$lib/models/Auth/AuthStep.svelte";
    import type { AuthStep } from '$lib/models/rustModels/AuthStep';
    import type {PasswordDataClientShort} from "$lib/models/rustModels/PasswordDataClientShort"
	import {pageManager} from "$lib/models/MainManager/MainManager.svelte";
	import {t} from '$lib/models/Lang';

    let isPushed = $state(false);

    async function handleAuthSubmit() {
        if (isPushed) return;
       
        if (
            !currAuthStep.data.persInn.isValid || 
            !currAuthStep.data.compInn.isValid ||
            !currAuthStep.data.kpp.isValid ||
            !currAuthStep.data.password.isValid
        ) return;

        const sendData: PasswordDataClientShort = {
            password: currAuthStep.data.password.value,
            pers_inn: currAuthStep.data.persInn.value,
            comp_inn: currAuthStep.data.compInn.value,
            kpp: currAuthStep.data.kpp.value
        };

        isPushed = true;

       
        try {
            let nextStep = await invoke<AuthStep>('cmd_session_by_password', {
                data: sendData
            });
			pageManager.compName = await invoke<string>("cmd_get_comp_name", {});
            isPushed = false;
            currAuthStep.step = nextStep;

        } catch (err) {
            console.error("Критическая ошибка cmd_auth_with_password:", err);
            let nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isPushed = false;
            currAuthStep.step = nextStep;
        }
    }

</script>

<div class="w-40 x-self-l">
	<div class='w-v100'>
		<label class='label-close' for="AuthPassPersInn">
			{t('Aut_PasWor_0')}
			<span class='input-tool' data-input-tool={t('Aut_PasWor_1')}>?</span>
		</label>
		<input 
			id="AuthPassPersInn"
			class="input-gr"
			type="text" 
			bind:value={currAuthStep.data.persInn.value} 
			disabled={isPushed}
			placeholder={t('Aut_PasWor_2')}
			class:input-error={!currAuthStep.data.persInn.isValid}
		/>
	</div>
</div>
	

<div class="w-40 x-self-l">
	<div class='w-v50'>
		<label class='label-close' for="AuthPasscompInn">
			{t('Aut_PasWor_3')}
			<span class='input-tool' data-input-tool={t('Aut_PasWor_4')}>?</span>
		</label>
		<input 
			class="input-gr"
			id="AuthPasswcompInn" 
			type="text" 
			bind:value={currAuthStep.data.compInn.value}
			disabled={isPushed}
			placeholder={t('Aut_PasWor_5')}
			class:input-error={!currAuthStep.data.compInn.isValid}/>
	</div>

	<div class='w-v50'>
		<label class='label-close' for="AuthPasswkpp">
			{t('Aut_PasWor_6')}
			<span class='input-tool' data-input-tool={t('Aut_PasWor_7')}>?</span>
		</label>
		<input 
			class="input-gr"
			id="AuthPasswkpp" 
			type="text" 
			bind:value={currAuthStep.data.kpp.value}
			disabled={isPushed} 
			placeholder={t('Aut_PasWor_8')}
			class:input-error={!currAuthStep.data.kpp.isValid}/>
	</div>
</div>

<div class="w-40 x-self-l">
	<div class='w-v50'>
		<label class='label-close' for="AuthPasswpassword">{t('Aut_PasWor_9')}</label>
		<input 
			id="AuthPasswpassword" 
			class="input-gr"
			type="password" 
			bind:value={currAuthStep.data.password.value}
			disabled={isPushed} 
			placeholder={t('Aut_PasWor_10')}
			
			class:input-error={!currAuthStep.data.password.isValid}/>
	</div>
	
	<div class='w-v50'>
		<label class='label-close' for='AuthPassEnterBut'>
			&nbsp;
		</label>
		<button 
			type="button" 
			class="but-gr x-self-c"
			onclick={handleAuthSubmit}
			disabled={
				isPushed || 
				!currAuthStep.data.persInn.isValid || 
				!currAuthStep.data.compInn.isValid || 
				!currAuthStep.data.kpp.isValid || 
				!currAuthStep.data.password.isValid
			}
			id="AuthPassEnterBut"
		>
			<span class="span-cut">
				{#if isPushed}{t('Aut_PasWor_11')}{:else}{t('Aut_PasWor_12')}{/if}
			</span>
		</button>
	</div>
</div>
