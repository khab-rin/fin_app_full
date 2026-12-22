<script lang='ts'>
    import {onMount} from "svelte";
	import { invoke } from "@tauri-apps/api/core";
	
    import {currAuthStep} from "$lib/models/Auth/AuthStep.svelte";
    import type {AuthStep} from "$lib/models/rustModels/AuthStep";

    import type {RegInitData} from "$lib/models/rustModels/RegInitData";
    import type {BoxUuid} from "$lib/models/rustModels/BoxUuid";

	import {t} from '$lib/models/Lang';

    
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

<section class='w-60 x-self-l'>
    <div class='w-v33'>
        <label class='label-close' for="surName">
			{t("Aut_RegSte1_0")} <!-- Фамилия | Last name -->
		</label>
        <input 
            id="surName" 
            type="text" 
            bind:value={currAuthStep.data.surName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21") /* Только русские буквы | Only Russian letters */}
            class="input-gr"
            class:input-error={!currAuthStep.data.surName.isValid}
        />
    </div>

    <div class='w-v33'>
        <label class='label-close' for="firstName">
			{t("Aut_RegSte1_1")} <!-- Имя | First name -->
		</label>
        <input 
            id="firstName" 
            type="text" 
            bind:value={currAuthStep.data.firstName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21") /* Только русские буквы | Only Russian letters */}
            class="input-gr"
            class:input-error={!currAuthStep.data.firstName.isValid}
        />
    </div>

    <div class='w-v33'>
        <label class='label-close' for="midName">
			{t("Aut_RegSte1_2")} <!-- Отчество (при наличии) | Middle name (if any) -->
		</label>
        <input 
            id="midName" 
            type="text" 
            bind:value={currAuthStep.data.midName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21") /* Только русские буквы | Only Russian letters */}
            class="input-gr"
            class:input-error={!currAuthStep.data.midName.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="persInn">
			{t("Aut_RegSte1_3")} <!-- Личный ИНН | Personal Tax ID -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_4")}>?</span> <!-- Валидация по алгоритму ФНС | Validation by FTS algorithm -->
		</label>
        <input 
            id="persInn" 
            type="text" 
            bind:value={currAuthStep.data.persInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_22") /* 12 цифр | 12 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.persInn.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="snils">
			{t("Aut_RegSte1_5")} <!-- СНИЛС | SNILS -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_6")}>?</span> <!-- Валидация по алгоритму ФНС | Validation by FTS algorithm -->
		</label>
        <input 
            id="snils" 
            type="text" 
            bind:value={currAuthStep.data.snils.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_23") /* Формат: 000-000-000 00 | Format: 000-000-000 00 */}
            class="input-gr"
            class:input-error={!currAuthStep.data.snils.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="compInn">
			{t("Aut_RegSte1_7")} <!-- ИНН Организации | Organization Tax ID -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_8")}>?</span> <!-- Валидация по алгоритму ФНС | Validation by FTS algorithm -->
		</label>
        <input 
            id="compInn" 
            type="text" 
            bind:value={currAuthStep.data.compInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_24") /* 10 цифр | 10 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.compInn.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="kpp">
			{t("Aut_RegSte1_9")} <!-- КПП | KPP -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_10")}>?</span> <!-- Валидация по алгоритму ФНС, для ип - [0, _] | Validation by FTS algorithm, for individual entrepreneurs - [0, _] -->
		</label>
        <input 
            id="kpp" 
            type="text" 
            bind:value={currAuthStep.data.kpp.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_25") /* 9 цифр | 9 digits */}
            class="input-gr"
            class:input-error={!currAuthStep.data.kpp.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="phone">{t("Aut_RegSte1_11")}</label> <!-- Номер телефона | Phone number -->
        <input 
            id="phone" 
            type="tel" 
            bind:value={currAuthStep.data.phone.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_26") /* +7 (900) 000-00-00 | +7 (900) 000-00-00 */}
            class="input-gr"
            class:input-error={!currAuthStep.data.phone.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="email">{t("Aut_RegSte1_12")}</label> <!-- Электронная почта | Email -->
        <input 
            id="email" 
            type="email" 
            bind:value={currAuthStep.data.email.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_27") /* example@mail.ru | example@mail.ru */}
            class="input-gr"
            class:input-error={!currAuthStep.data.email.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>

    <div class='w-v50'>
        <label class='label-close' for="password">
			{t("Aut_RegSte1_13")} <!-- Придумайте пароль приложения | Create application password -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_14")}>?</span> <!-- Не менее 8 любых символов | At least 8 any characters -->
		</label>
        <input 
            id="password" 
            type="password" 
            bind:value={currAuthStep.data.password.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_28") /* Минимум 8 символов | Minimum 8 characters */}
            class="input-gr"
            class:input-error={!currAuthStep.data.password.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="passwordRepeat">
			{t("Aut_RegSte1_15")} <!-- Повторите пароль | Repeat password -->
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_16")}>?</span> <!-- Требуется совпадение | Match required -->
		</label>
        <input 
            id="passwordRepeat" 
            type="password" 
            bind:value={passwordRepeat} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_29") /* Введите пароль еще раз | Enter password again */}
            class="input-gr"
            class:input-error={currAuthStep.data.password.value !== passwordRepeat || passwordRepeat == ""}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
	<div  class='w-g100'>
		<button 
			type="button" 
			onclick={finishStep1}
			disabled={isPushedMakeDocs || isDataValid}
			class="but-gr"
			id="auth-make-doc-button"
		>
			<span class="x-self-c">
				{#if isPushedMakeDocs}
					<span class='loading-content'>
						<span class='loading-spinner'></span>
						{t("Aut_RegSte1_18")} <!-- Формирование файлов | Generating files -->
					</span>
				{:else}
					{t("Aut_RegSte1_17")} <!-- Сформировать файлы | Generate files -->
				{/if}
			</span>
		</button>
	</div>
</section>


<section class="w-40">
	<div class='w-v50'>
		<button
			class="but-pu"
			type="button"
			onclick={()=>{
				currAuthStep.loadUser1();
			}}
		>
			<span class='w-g100 x-ce'>
				{t("Aut_RegSte1_19")} <!-- Автозаполнение менеджер | Auto-fill manager -->
			</span>
		</button>
	</div>
	
	<div class='w-v50'>
		<button
			class="but-pu"
			type="button"
			onclick={()=>{
				currAuthStep.loadUser2();
			}}
		>
			<span class='w-g100 x-ce'>
				{t("Aut_RegSte1_20")} <!-- Автозаполнение сотрудник | Auto-fill employee -->
			</span>
		</button>
	</div>
	
</section>


