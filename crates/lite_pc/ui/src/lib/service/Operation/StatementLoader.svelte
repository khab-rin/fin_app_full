<script lang='ts'>
    import {onMount} from 'svelte';
    import {invoke} from '@tauri-apps/api/core';
    import {open as OpenFileDialog} from '@tauri-apps/plugin-dialog';
    import {FieldValidator} from '$lib/models/Auth/FieldValidator.svelte';

    import type {OperationStep} from '$lib/models/rustModels/OperationStep';
    import type {RasBicAcc} from '$lib/models/rustModels/RasBicAcc';
	import { operStep } from '$lib/models/Operation/OperationManager.svelte';
	import {t} from '$lib/models/Lang';

    let path = $state('');
    let selectedBankAcc = $state<RasBicAcc | null>(null);
    let bankAccounts = $state<RasBicAcc[]>([]);

    let isPushedAccLoad = $state(false);
    let isPushFileLoad = $state(false);
    let isPushParseStatement = $state(false);
    let isPushAddAcc = $state(false);

    let bic = new FieldValidator('Bic', "");
    let rasAcc = new FieldValidator('RasAcc', "");
    let bankAccReady = $derived(
        !bic.isValid || !rasAcc.isValid
    );

    let parseStatementDisabled = $derived(
        isPushParseStatement ||
        path === '' ||
        selectedBankAcc === null
    );
	
	function bankAccStr(bankAcc: RasBicAcc | null) {
		if (bankAcc == null) {
			return t('Ope_StaLoa_0')
		} else {
			return `${t('Ope_StaLoa_16')} ${bankAcc.bic}${t('Ope_StaLoa_17')} ${bankAcc.ras_acc}`
		}
	}

    let dialogRef = $state<HTMLDialogElement | null>(null);

    function openAccModal() {
        if (dialogRef) dialogRef.showModal();
    }

    function closeAccModal() {
        if (dialogRef) dialogRef.close();
    }

    function selectAcc(acc: RasBicAcc) {
        if (isPushedAccLoad) return;

        isPushedAccLoad = true;

        selectedBankAcc = acc;
        closeAccModal();

        isPushedAccLoad = false;
        
    }

    async function selectFile() {
        if (isPushFileLoad) return;
        isPushFileLoad = true;

        try {
            const selected = await OpenFileDialog({
                multiple: false,
                directory: false,
                title: t('Ope_StaLoa_1'),
                filters: [{name: t('Ope_StaLoa_2'), extensions: ["txt"]}]
            });

            if (selected) {
                if (typeof selected === 'string') {
                    path = selected;
                    isPushFileLoad = false;
                } else {
                    isPushFileLoad = false;
                }
            } else {
                isPushFileLoad = false;
            }
        } catch(err) {
            const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
            console.error("get_own_bank_accs FAILED BY PATH LOAD, err = ", err);
            operStep.step = next_step;
        }
    }

    async function freshAccs() {
        try {
            bankAccounts = await invoke<RasBicAcc[]>('cmd_get_comp_bank_accs', {});

        } catch (err) {
            const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
            console.error("cmd_get_own_bank_accs FAILED, err = ", err);
            operStep.step = next_step;
        }
    };

    async function addAcc() {
        if (isPushAddAcc) return;
        isPushAddAcc = true;
        try {
            let data = {
                bic: bic.value,
                rasAcc: rasAcc.value
            };
            bankAccounts = await invoke<RasBicAcc[]>('cmd_add_comp_bank_acc', data);
			bic.value = "";
			rasAcc.value = "";
            isPushAddAcc= false;

        } catch (err) {
            const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
            console.error("cmd_add_comp_bank_acc FAILED, err = ", err);
            isPushAddAcc= false;
            operStep.step = next_step;
        }
    };

    async function parseStatement() {
        if (isPushParseStatement) return;
        if (path == '') return;
        if (selectedBankAcc == null) return;

        isPushParseStatement = true;
        
        let data = {
            rasBicAcc: selectedBankAcc,
            path: path
        };


        try {
            const next_step: OperationStep = await invoke<OperationStep>("cmd_load_bank_statement", data);
            
            isPushParseStatement = false;
            operStep.step = next_step;
        } catch(err) {
            console.error("FUN cmd_load_bank_statement FAILED, err = ", err);
            const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
            isPushParseStatement = false;
            operStep.step = next_step;

        }
    }

    onMount(async() => {
        freshAccs()
    });


</script>

<dialog 
    bind:this={dialogRef} 
    class="dial-top-l"
    onclick={(e) => { if (e.target === dialogRef) closeAccModal(); }}
>
    <h5>{t('Ope_StaLoa_3')}</h5>
	{#if bankAccounts.length > 0}
		{#each bankAccounts as acc (acc)}
			<section class='w-100'>
				<div class='w-v100'>
					<button 
						type="button" 
						class="but-ye"
						onclick={() => selectAcc(acc)}
					>
						<span>
							{bankAccStr(acc)}
						</span>
					</button>
				</div>
			</section>	
		{/each}
		
	{:else}
		<p>{t('Ope_StaLoa_4')}</p>
	{/if}
	<section class='w-100'>
		<div class='w-v100'>
			<button class="but-ye"
				type="button"
				onclick={closeAccModal}
				>	
				<span>
					{t('Ope_StaLoa_5')}
				</span>
			</button>
		</div>
	</section>
</dialog>

<section class='w-40'>
    <div class='w-v100'>
        <label class="label-close" for="statementPath">
            {t('Ope_StaLoa_6')}
        </label>
        <input
            type='text'
            id='statementPath'
            value={path}
            class='input-gr'

        />
		<button
			type='button'
			id='statementPathButton'
			class='but-gr'
			onclick={selectFile}
			disabled={isPushFileLoad}
		>
			{t('Ope_StaLoa_7')}
		</button>
	</div>
</section>
 
<section class='w-40'>
	<div class='w-g100'>
		<button
			type="button"
			class="but-gr"
			disabled={isPushedAccLoad}
			
			onclick={openAccModal}
		>

			<span class="wide-button-span">
				{bankAccStr(selectedBankAcc)}
			</span>
		</button>
	</div>
</section>
	

<section class='w-40'>
	<div class='w-g100'>
		<button
			type='button'
			class='but-gr'
			disabled={parseStatementDisabled}
			onclick ={parseStatement}
		>	
			{#if isPushParseStatement}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Ope_StaLoa_8')}
				</span>
			{:else}
				{t('Ope_StaLoa_9')}
			{/if}
			
		</button>
	</div>
</section>



<section class='w-40'>
    <div class='w-v25'>
        <label class='label-close' for='inputBic'>
            {t('Ope_StaLoa_10')}
        </label>
        <input
            type='text'
            id='inputBic'
            bind:value={bic.value}
            disabled={isPushAddAcc}
            placeholder="{t('Ope_StaLoa_11')}"
            class='input-ye'
            class:input-error={!bic.isValid}
        />
    </div>

    <div class='w-v40'>
        <label class='label-close' for='operStateLoaderRassAcc'>
            {t('Ope_StaLoa_12')}
        </label>
        <input
            type='text'
            id='operStateLoaderRassAcc'
            bind:value={rasAcc.value}
            disabled={isPushAddAcc}
            placeholder="{t('Ope_StaLoa_13')}"
            class='input-ye'
            class:input-error={!rasAcc.isValid}
        />
    </div>

	<div class='w-v35'>
		<button
			type='button'
			class='but-gr'
			disabled={isPushAddAcc || bankAccReady}
			onclick ={addAcc}
		>	
			{#if isPushAddAcc}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Ope_StaLoa_14')}
				</span>
			{:else}
				{t('Ope_StaLoa_15')}
			{/if}
		</button>
	</div>
</section>
