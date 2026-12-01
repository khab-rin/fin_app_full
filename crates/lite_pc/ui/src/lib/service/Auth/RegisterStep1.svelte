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
			{t("Aut_RegSte1_0")}
		</label>
        <input 
            id="surName" 
            type="text" 
            bind:value={currAuthStep.data.surName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21")}
            class="input-gr"
            class:input-error={!currAuthStep.data.surName.isValid}
        />
    </div>

    <div class='w-v33'>
        <label class='label-close' for="firstName">
			{t("Aut_RegSte1_1")}
		</label>
        <input 
            id="firstName" 
            type="text" 
            bind:value={currAuthStep.data.firstName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21")}
            class="input-gr"
            class:input-error={!currAuthStep.data.firstName.isValid}
        />
    </div>

    <div class='w-v33'>
        <label class='label-close' for="midName">
			{t("Aut_RegSte1_2")}
		</label>
        <input 
            id="midName" 
            type="text" 
            bind:value={currAuthStep.data.midName.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_21")}
            class="input-gr"
            class:input-error={!currAuthStep.data.midName.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="persInn">
			{t("Aut_RegSte1_3")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_4")}>?</span>
		</label>
        <input 
            id="persInn" 
            type="text" 
            bind:value={currAuthStep.data.persInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_22")}
            class="input-gr"
            class:input-error={!currAuthStep.data.persInn.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="snils">
			{t("Aut_RegSte1_5")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_6")}>?</span>
		</label>
        <input 
            id="snils" 
            type="text" 
            bind:value={currAuthStep.data.snils.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_23")}
            class="input-gr"
            class:input-error={!currAuthStep.data.snils.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="compInn">
			{t("Aut_RegSte1_7")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_8")}>?</span>
		</label>
        <input 
            id="compInn" 
            type="text" 
            bind:value={currAuthStep.data.compInn.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_24")}
            class="input-gr"
            class:input-error={!currAuthStep.data.compInn.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="kpp">
			{t("Aut_RegSte1_9")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_10")}>?</span>
		</label>
        <input 
            id="kpp" 
            type="text" 
            bind:value={currAuthStep.data.kpp.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_25")}
            class="input-gr"
            class:input-error={!currAuthStep.data.kpp.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>
    <div class='w-v50'>
        <label class='label-close' for="phone">{t("Aut_RegSte1_11")}</label>
        <input 
            id="phone" 
            type="tel" 
            bind:value={currAuthStep.data.phone.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_26")}
            class="input-gr"
            class:input-error={!currAuthStep.data.phone.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="email">{t("Aut_RegSte1_12")}</label>
        <input 
            id="email" 
            type="email" 
            bind:value={currAuthStep.data.email.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_27")}
            class="input-gr"
            class:input-error={!currAuthStep.data.email.isValid}
        />
    </div>
</section>

<section class='w-40 x-self-l'>

    <div class='w-v50'>
        <label class='label-close' for="password">
			{t("Aut_RegSte1_13")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_14")}>?</span>
		</label>
        <input 
            id="password" 
            type="password" 
            bind:value={currAuthStep.data.password.value} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_28")}
            class="input-gr"
            class:input-error={!currAuthStep.data.password.isValid}
        />
    </div>

    <div class='w-v50'>
        <label class='label-close' for="passwordRepeat">
			{t("Aut_RegSte1_15")}
			<span class='input-tool' data-input-tool={t("Aut_RegSte1_16")}>?</span>
		</label>
        <input 
            id="passwordRepeat" 
            type="password" 
            bind:value={passwordRepeat} 
            disabled={isPushedMakeDocs}
            placeholder={t("Aut_RegSte1_29")}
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
						{t("Aut_RegSte1_18")}
					</span>
				{:else}
					{t("Aut_RegSte1_17")}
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
				{t("Aut_RegSte1_19")}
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
				{t("Aut_RegSte1_20")}
			</span>
		</button>
	</div>
	
</section>


