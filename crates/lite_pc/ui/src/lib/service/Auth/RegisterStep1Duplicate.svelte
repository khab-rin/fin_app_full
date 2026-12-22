<script lang='ts'>
    import {onMount} from 'svelte';
    import {currAuthStep} from '$lib/models/Auth/AuthStep.svelte';
    import {AuthStepType} from '$lib/models/Auth/AuthValues';
	import {t} from '$lib/models/Lang';

    let surName = "";
    let firstName = "";
    let midName = "";
    let persInn = "";
    let snils = "";
    let compInn = "";
    let kpp = "";
    let phone = "";
    let email = "";

    onMount(async() => {
        if (AuthStepType.RegisterStep1Duplicate in currAuthStep.step) {
            const data = currAuthStep.step.RegisterStep1Duplicate;
            surName = data.sur_name;
            firstName = data.first_name;
            midName = data.mid_name;
            persInn = data.pers_inn;
            snils = data.snils;
            compInn = data.comp_inn;
            kpp = data.kpp;
            phone = data.phone;
            email = data.email;
             
        } else {
            console.error("asdf");
        }
    });

</script>

<div class='w-60 x-self-l'>
	<h4 class='w-v100 x-ce'>{t('Aut_RegSte1Dup_0')}</h4> <!-- Данные дубликата | Duplicate data -->
</div>

<div class="w-60 x-self-l">
	<div class='w-v33 x-self-c'>
		<label class='label-close' for='AuthDuplSurName'>
			{t('Aut_RegSte1Dup_1')} <!-- Фамилия | Last name -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={surName}
			type='text'
			id='AuthDuplSurName'
		>
	</div>

	<div class='w-v33 x-self-c'>
		<label class='label-close' for='AuthDuplName'>
			{t('Aut_RegSte1Dup_2')} <!-- Имя | First name -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={firstName}
			type='text'
			id='AuthDuplName'
		>
	</div>

	<div class='w-v33 x-self-c'>
		<label class='label-close' for='AuthDuplMidName'>
			{t('Aut_RegSte1Dup_3')} <!-- Отчество | Middle name -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={midName}
			type='text'
			id='AuthDuplMidName'
		>
	</div>
</div>

<div class='w-50 x-self-l'>
	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDuplPersInn'>
			{t('Aut_RegSte1Dup_4')} <!-- ИНН физлица | Personal Tax ID -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={persInn}
			type='text'
			id='AuthDuplPersInn'
		>
	</div>

	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDuplSnils'>
			{t('Aut_RegSte1Dup_5')} <!-- СНИЛС | SNILS -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={snils}
			type='text'
			id='AuthDuplSnils'
		>
	</div>
</div>


<div class='w-50 x-self-l'>
	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDupCompInn'>
			{t('Aut_RegSte1Dup_6')} <!-- ИНН организации | Organization Tax ID -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={compInn}
			type='text'
			id='AuthDupCompInn'
		>
	</div>

	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDupKpp'>
			{t('Aut_RegSte1Dup_7')} <!-- КПП | KPP -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={kpp}
			type='text'
			id='AuthDupKpp'
		>
	</div>
</div>

<div class="w-50 x-self-l">
	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDupPhone'>
			{t('Aut_RegSte1Dup_8')} <!-- Телефон | Phone -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={phone}
			type='text'
			id='AuthDupPhone'
		>
	</div>

	<div class='w-v50 x-self-l'>
		<label class='label-close' for='AuthDupEmail'>
			{t('Aut_RegSte1Dup_9')} <!-- Email | Email -->
		</label>
		<input
			class='input-ye'
			disabled={true}
			bind:value={email}
			type='text'
			id='AuthDupEmail'
		>
	</div>
</div>