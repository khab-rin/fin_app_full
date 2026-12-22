<script lang='ts'>
    import { invoke } from "@tauri-apps/api/core";
    import { currAuthStep } from "$lib/models/Auth/AuthStep.svelte";
    import type { AuthStep } from '$lib/models/rustModels/AuthStep';
    import type {PasswordDataClientShort} from "$lib/models/rustModels/PasswordDataClientShort";
	import {pageManager} from "$lib/models/MainManager/MainManager.svelte";
	import {t} from "$lib/models/Lang";

	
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

<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="persInn">
			{t("Aut_PasWor_0")} <!-- ИНН физического лица | Individual TIN -->
			<span class="input-tool" data-input-tool={t('Aut_PasWor_10')}>?</span> <!-- Валидация по алгоритму ФНС | Validation according to the Federal Tax Service algorithm -->
		</label>
		<input 
			id="persInn"
			class="input-gr"
			type="text" 
			bind:value={currAuthStep.data.persInn.value} 
			disabled={isPushed}
			placeholder={t("Aut_PasWor_1") /* 12 цифр ИНН ФЛ | 12-digit individual TIN */}
			class:input-error={!currAuthStep.data.persInn.isValid}
		/>
	</div>
</div>

<div class="w-100">

	<div class="w-v100">
		<label class="label-close" for="compInn">
			{t("Aut_PasWor_2")} <!-- ИНН организации | Organization TIN -->
			<span class="input-tool" data-input-tool={t('Aut_PasWor_11')}>?</span> <!-- Валидация по алгоритму ФНС | Validation according to the Federal Tax Service algorithm -->
		</label>
		<input 
			class="input-gr"
			id="innOrg" 
			type="text" 
			bind:value={currAuthStep.data.compInn.value}
			disabled={isPushed}
			placeholder={t("Aut_PasWor_3") /* 10 цифр ИНН ЮЛ | 10-digit organization TIN */}
			class:input-error={!currAuthStep.data.compInn.isValid}/>
	</div>
</div>


<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="kpp">
			{t("Aut_PasWor_4")} <!-- КПП организации | Organization KPP -->
			<span class="input-tool" data-input-tool={t('Aut_PasWor_12')}>?</span> <!-- Валидация по алгоритму ФНС, для ип - [0, _] | Validation according to the Federal Tax Service algorithm; for individual entrepreneurs: [0, _] -->
		</label>
		<input 
			class="input-gr"
			id="kppOrg" 
			type="text" 
			bind:value={currAuthStep.data.kpp.value}
			disabled={isPushed} 
			placeholder={t("Aut_PasWor_5") /* 9 знаков КПП | 9-character KPP */}
			class:input-error={!currAuthStep.data.kpp.isValid}/>
	</div>
</div>


<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="password">
			{t("Aut_PasWor_6")} <!-- Пароль | Password -->
			<span class="input-tool" data-input-tool={t('Aut_PasWor_13')}>?</span> <!-- Не менее 8 символов | At least 8 characters -->
		</label>
		<input 
			id="password" 
			class="input-gr"
			type="password" 
			bind:value={currAuthStep.data.password.value}
			disabled={isPushed} 
			placeholder={t("Aut_PasWor_7") /* Введите пароль | Enter password */}
			
			class:input-error={!currAuthStep.data.password.isValid}/>
	</div>
</div>


<div class="w-100">
	<button 
		type="button" 
		class="but-gr"
		onclick={handleAuthSubmit}
		disabled={
			isPushed || 
			!currAuthStep.data.persInn.isValid || 
			!currAuthStep.data.compInn.isValid || 
			!currAuthStep.data.kpp.isValid || 
			!currAuthStep.data.password.isValid
		}
		
		id="auth-submit-button"
	>	
		{#if isPushed}
			<span class="loading-content">
				<span class="loading-spinner"></span>
				{t("Aut_PasWor_9")} <!-- Авторизация... | Logging in... -->
			</span>
		{:else}
			{t("Aut_PasWor_8")} <!-- Авторизоваться | Log in -->
		{/if}
	</button>

</div>
