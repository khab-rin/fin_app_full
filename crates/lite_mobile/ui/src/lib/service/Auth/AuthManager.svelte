<script lang='ts'>
    import { currAuthStep } from "$lib/models/Auth/AuthStep.svelte";
    import {AuthStepType} from "$lib/models/Auth/AuthValues";

    import type { AuthStep } from "$lib/models/rustModels/AuthStep";
	import {t} from "$lib/models/Lang";

    let isPassword = $derived(AuthStepType.Password in currAuthStep.step);
    let isRegistrerStep1 = $derived(AuthStepType.RegisterStep1 in currAuthStep.step);
    let isRegistrerStep2 = $derived(AuthStepType.RegisterStep2 in currAuthStep.step);
    let isNickName = $derived(AuthStepType.NickName in currAuthStep.step);

    function goToPassword() {
        let nextStep: AuthStep = { Password: { text: "Nothing" } };
        currAuthStep.step = nextStep;
    }

    function goToRegisterStep1() {
        let nextStep: AuthStep = { RegisterStep1: { text: "RegisterStep1" } };
        currAuthStep.step = nextStep;
    }

    function goToRegisterStep2() {
        let nextStep: AuthStep = { RegisterStep2: { text: "RegisterStep2" } };
        currAuthStep.step = nextStep;
    }

    function goToNickName() {
        let nextStep: AuthStep = { NickName: { text: "Nothing" } };
        currAuthStep.step = nextStep;
    }
</script>

<div class="w-100">
	<p class="x-cont-c x-self-c with-info">
		{currAuthStep.currentText}
	</p>
</div>


{#if currAuthStep.getPage}
    {@const ChosenPage = currAuthStep.getPage}
    <ChosenPage />
{:else}
    <p>{t('Aut_AutMan_0')}</p> <!-- Загрузка или ошибка... | Loading or error... -->
{/if}


<div class="w-100">
	<h6 class="x-self-c x-cont-c"> {t('Aut_AutMan_1')} </h6> <!-- Навигация по авторизации | Authorization navigation -->
</div>


<section class="w-100">
	<div class="w-v50">
		<button
			class="but-pu"
			type="button"
			hidden={isPassword}
			onclick={goToPassword}
		>
			<span class="t-carry-cut">
				{t('Aut_AutMan_2')} <!-- Вход по паролю | Log in with password -->
			</span>
		</button>
	</div>
	
	<div class="w-v50">
		<button
			class="but-pu"
			type="button"
			hidden={isRegistrerStep1}
			onclick={goToRegisterStep1}
		>	
			<span class="t-carry-cut">
				{t('Aut_AutMan_3')} <!-- Регистрация шаг 1 | Registration step 1 -->
			</span>
		</button>
	</div>
</section>

<section class="w-100">
	<div class="w-v50">
		<button
			class="but-pu"
			type="button"
			hidden={isRegistrerStep2}
			onclick={goToRegisterStep2}
		>
			<span class="t-carry-cut">
				{t('Aut_AutMan_4')} <!-- Регистрация шаг 2 | Registration step 2 -->
			</span>
			
		</button>
	</div>
	
	<div class="w-v50">
		<button
			class="but-pu"
			type="button"
			hidden={isNickName}
			onclick={goToNickName}
		>
			<span class="t-carry-cut">
				{t('Aut_AutMan_5')} <!-- Войти как | Log in as -->
			</span>
		</button>
	</div>
	
</section>
