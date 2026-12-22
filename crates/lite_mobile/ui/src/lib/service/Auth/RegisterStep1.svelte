<script lang='ts'>
    import {onMount} from "svelte";
	import { invoke } from "@tauri-apps/api/core";
	
    import {currAuthStep} from "$lib/models/Auth/AuthStep.svelte";
    import type {AuthStep} from "$lib/models/rustModels/AuthStep";

    import type {RegInitData} from "$lib/models/rustModels/RegInitData";
    import type {BoxUuid} from "$lib/models/rustModels/BoxUuid";
	import {t} from "$lib/models/Lang";

    
    let isPushedMakeDocs = $state(false);

    let passwordRepeat = $state("");

    let deviceId = "";
    
    let isDataValid = $derived(
        !currAuthStep.data.surName.isValid ||
        !currAuthStep.data.firstName.isValid ||
        !currAuthStep.data.midName.isValid ||
        !currAuthStep.data.persInn.isValid ||
        !currAuthStep.data.snils.isValid ||
        !currAuthStep.data.compInn.isValid ||
        !currAuthStep.data.kpp.isValid ||
        !currAuthStep.data.phone.isValid ||
        !currAuthStep.data.email.isValid ||
        !currAuthStep.data.password.isValid ||
        currAuthStep.data.password.value != passwordRepeat
    );

    async function finishStep1() {
        if (isPushedMakeDocs) return;
        isPushedMakeDocs = true;
        const regInitData: RegInitData = {
            surName: currAuthStep.data.surName.value,
            firstName: currAuthStep.data.firstName.value,
            midName: currAuthStep.data.midName.value.trim() || null,
            persInn: currAuthStep.data.persInn.value,
            snils: currAuthStep.data.snils.value,
            compInn: currAuthStep.data.compInn.value,
            kpp: currAuthStep.data.kpp.value,
            phone: currAuthStep.data.phone.value,
            email: currAuthStep.data.email.value,
            password: currAuthStep.data.password.value,
            deviceId: deviceId
        };

        try {
            const nextStep = await invoke<AuthStep>("cmd_register_step1", 
                {data: regInitData}
            );
            isPushedMakeDocs = false;
            currAuthStep.step = nextStep;
        } catch (err) {
            console.error("makeInitDocs FAILED, ERR = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isPushedMakeDocs = false;
            currAuthStep.step = nextStep;
        }
    }

    onMount(async() => {
        try {
            deviceId = await invoke<BoxUuid>("cmd_get_device_id", {}); 
        } catch(err) {
            console.error("FAILED BY cmd_register_step1, err = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            currAuthStep.step = nextStep;
        }
    });

</script>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="surName">
			{t("Aut_RegSte1_0")} <!-- Фамилия | Last name -->
		</label>
        <input 
            id="surName" 
            type="text" 
            bind:value={currAuthStep.data.surName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_1") /* Только русские буквы | Russian letters only */}
            class="input-gr"
            class:input-error={!currAuthStep.data.surName.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="firstName">{t("Aut_RegSte1_2")}</label> <!-- Имя | First name -->
        <input 
            id="firstName" 
            type="text" 
            bind:value={currAuthStep.data.firstName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_3") /* Только русские буквы | Russian letters only */}
            class="input-gr"
            class:input-error={!currAuthStep.data.firstName.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="midName">{t("Aut_RegSte1_4")}</label> <!-- Отчество (при наличии) | Middle name (if applicable) -->
        <input 
            id="midName" 
            type="text" 
            bind:value={currAuthStep.data.midName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_5") /* Только русские буквы | Russian letters only */}
            class="input-gr"
            class:input-error={!currAuthStep.data.midName.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="persInn">
			{t("Aut_RegSte1_6")} <!-- Личный ИНН | Personal TIN -->
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_25')}>?</span> <!-- Валидаця по алгоритму ФНС | Validation according to the Federal Tax Service algorithm -->
		</label>
        <input 
            id="persInn" 
            type="text" 
            bind:value={currAuthStep.data.persInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_7") /* 12 цифр | 12 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.persInn.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="snils">
			{t("Aut_RegSte1_8")} <!-- СНИЛС | SNILS -->
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_26')}>?</span> <!-- Валидаця по алгоритму ФНС | Validation according to the Federal Tax Service algorithm -->
		</label>
        <input 
            id="snils" 
            type="text" 
            bind:value={currAuthStep.data.snils.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_9") /* Формат: 000-000-000 00 | Format: 000-000-000 00 */}
            class="input-gr"
            class:input-error={!currAuthStep.data.snils.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="compInn">
			{t("Aut_RegSte1_10")} <!-- ИНН Организации | Organization TIN -->
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_27')}>?</span> <!-- Валидаця по алгоритму ФНС | Validation according to the Federal Tax Service algorithm -->
		</label>
        <input 
            id="compInn" 
            type="text" 
            bind:value={currAuthStep.data.compInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_11") /* 10 цифр | 10 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.compInn.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="kpp">
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_28')}>?</span> <!-- Валидаця по алгоритму ФНС, [_, 0] для ИП | Validation according to the Federal Tax Service algorithm; [_, 0] for individual entrepreneurs -->
			{t("Aut_RegSte1_12")} <!-- КПП | KPP -->
		</label>
        <input 
            id="kpp" 
            type="text" 
            bind:value={currAuthStep.data.kpp.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_13") /* 9 цифр | 9 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.kpp.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="phone">{t("Aut_RegSte1_14")}</label> <!-- Номер телефона | Phone number -->
        <input 
            id="phone" 
            type="tel" 
            bind:value={currAuthStep.data.phone.value} 
            disabled={isPushedMakeDocs}
            placeholder="+7 (900) 000-00-00"
            class="input-gr"
            class:input-error={!currAuthStep.data.phone.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="email">{t("Aut_RegSte1_15")}</label> <!-- Электронная почта | Email -->
        <input 
            id="email" 
            type="email" 
            bind:value={currAuthStep.data.email.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_16") /* example@mail.ru | example@mail.ru */}
            class="input-gr"
            class:input-error={!currAuthStep.data.email.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="password">
			{t("Aut_RegSte1_17")} <!-- Придумайте пароль приложения | Create an application password -->
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_29')}>?</span> <!-- Минимум 8 любым символов | At least 8 characters -->
		</label>
        <input 
            id="password" 
            type="password" 
            bind:value={currAuthStep.data.password.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_18") /* Минимум 8 символов | At least 8 characters */}
            class="input-gr"
            class:input-error={!currAuthStep.data.password.isValid}
        />
    </div>
</div>

<div class="w-100">
    <div class="w-v100">
        <label class="label-close" for="passwordRepeat">
			{t("Aut_RegSte1_19")} <!-- Повторите пароль | Confirm password -->
			<span class="input-tool" data-input-tool={t('Aut_RegSte1_30')}>?</span> <!-- Совпадение с предыдущим вводом | Must match the previous entry -->
		</label>
        <input 
            id="passwordRepeat" 
            type="password" 
            bind:value={passwordRepeat} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_20") /* Введите пароль еще раз | Enter password again */}
            class="input-gr"
            class:input-error={currAuthStep.data.password.value !== passwordRepeat && passwordRepeat !== ""}
        />
    </div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button 
			type="button" 
			onclick={finishStep1}
			disabled={isPushedMakeDocs || !isDataValid}
			class="but-gr"
			id="auth-make-doc-button"
		>	
			{#if isPushedMakeDocs}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t("Aut_RegSte1_22")} <!-- Формирование файлов... | Generating files... -->
				</span>
			{:else}
				{t("Aut_RegSte1_21")} <!-- Сформировать файлы | Generate files -->
			{/if}
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<button 
			type="button" 
			onclick={()=>{
				currAuthStep.loadUser1();
			}}
			class="but-gr"
		>
			<span class="t-cut">
				{t("Aut_RegSte1_23")} <!-- Автозаполнение руководитель | Autofill (manager) -->
			</span>
			
		</button>
	</div>

	<div class="w-v50">
		<button 
			type="button" 
			onclick={()=>{
				currAuthStep.loadUser2();
			}}
			class="but-gr"
		>	
			<span class="t-cut">
				{t("Aut_RegSte1_24")} <!-- Автозаполнение сотрудник | Autofill (employee) -->
			</span>
		</button>
	</div>
</div>


