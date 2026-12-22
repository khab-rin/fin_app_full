<script lang='ts'>
    import { save } from "@tauri-apps/plugin-dialog";
    import { writeFile } from "@tauri-apps/plugin-fs";
	import {onMount} from 'svelte';
	import {t} from '$lib/models/Lang';

    import {reportManager} from '$lib/models/Reports/ReportsManager.svelte'
	import {ReportType} from '$lib/models/Reports/ReportValues';
	import type {ReportStep} from '$lib/models/rustModels/ReportStep';


	let xmlName = $state<string | null>(null); 
	let xmlFile = $state<Uint8Array | null>(null);
	let pdfName = $state<string | null>(null); 
	let pdfFile = $state<Uint8Array | null>(null);



    let xmlPathSaved = $state("");
    let pdfPathSaved = $state("");

    let xmlSavePushed = $state(false)
    let pdfSavePushed = $state(false)

    async function save_xml_file() {
		if (xmlSavePushed) {return;}
		if (xmlFile == null || xmlName == null) {return;}
        try {
            xmlSavePushed = true;
            const docPath = await save({
                title: t('Rep_SavFil_4'), // Сохранить файл | Save file
                defaultPath: xmlName,
                filters: [{name: t('Rep_SavFil_5'), extensions: ["xml"]}] // Документы xml | XML documents
            });

            if (docPath) {
                await writeFile(docPath, xmlFile);

                console.log("Документ успешно сохранен по пути:", docPath);

                xmlPathSaved = docPath;
                xmlSavePushed = false;

            } else {
                xmlSavePushed = false;
            }
        } catch(err) {
            console.error("XML FILE SAVING ERROR: ", err);
            xmlSavePushed = false;
            const nextStep: ReportStep = {TryLater: {text: "ClientServiceError"}};
            reportManager.step = nextStep;
        }
    }

    async function save_pdf_file() {
		if (pdfSavePushed) {return;}
		if (pdfFile == null || pdfName == null) {return;}
        try {
            pdfSavePushed = true;
            const docPath = await save({
                title: t('Rep_SavFil_6'), // Сохранить файл | Save file
                defaultPath: pdfName,
                filters: [{name: t('Rep_SavFil_7'), extensions: ["pdf"]}] // Документы pdf | PDF documents
            });

            if (docPath) {
                await writeFile(docPath, pdfFile);

                console.log("Документ успешно сохранен по пути:", docPath);
                pdfSavePushed = false;
				pdfPathSaved = docPath;

            } else {
                xmlSavePushed = false;
            }
        } catch(err) {
            console.error("XML FILE SAVING ERROR: ", err);
            xmlSavePushed = false;
            const nextStep: ReportStep = {TryLater: {text: "ClientServiceError"}};
            reportManager.step = nextStep;
        }
    }

	onMount(() => {
		if (ReportType.SaveFiles in reportManager.step) {
			xmlName = reportManager.step.SaveFiles.xml_name;
			xmlFile = new Uint8Array(reportManager.step.SaveFiles.xml_file);
			pdfName = reportManager.step.SaveFiles.pdf_name;
			pdfFile = new Uint8Array(reportManager.step.SaveFiles.pdf_file);
		} else {
			const nextStep: ReportStep = {TryLater: {text: "ClientServiceError"}};
			console.error("LogicError in Reports save files");
			reportManager.step = nextStep;
		}
	}) 
</script>



<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="xlsFile">
            {t('Rep_SavFil_0')} <!-- Сохранить XML файл | Save XML file -->
        </label>
  
        <input
            id="xlsFile"
            type="text"
            value={xmlPathSaved}
            class="input-gr"
        />
        <button
            type="button"
            class="but-gr"
            onclick={save_xml_file}
            disabled={xmlSavePushed}
            >
            {t('Rep_SavFil_1')} <!-- Сохранить | Save -->
        </button>

    </div>
</section>


<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="xlsFile">
            {t('Rep_SavFil_2')} <!-- Сохранить PDF файл | Save PDF file -->
        </label>
  
        <input
            id="xlsFile"
            type="text"
            value={pdfPathSaved}
            class="input-gr"
        />
        <button
            type="button"
            class="but-gr"
            onclick={save_pdf_file}
            disabled={pdfSavePushed}
            >
            {t('Rep_SavFil_3')} <!-- Сохранить | Save -->
        </button>
    </div>
</section>
