<script lang='ts'>
    import { save } from "@tauri-apps/plugin-dialog";
    import { writeFile } from "@tauri-apps/plugin-fs";
	import {t} from "$lib/models/Lang";
    import type { MchdStep } from "$lib/models/rustModels/MchdStep";
    import {MchdStepType} from "$lib/models/Mchd/MchdValues";
    import {currentMchdStep} from "$lib/models/Mchd/mchdManager.svelte";

    let xmlName = $derived(MchdStepType.SaveXmlDocFiles in currentMchdStep.step ? 
    currentMchdStep.step.SaveXmlDocFiles.xml_name : "");
    let xmlFile = $derived(MchdStepType.SaveXmlDocFiles in currentMchdStep.step ? 
        currentMchdStep.step.SaveXmlDocFiles.xml_file : []);

    let xmlFileBytes = $derived(new Uint8Array(xmlFile)); 

    let doc_name = $derived(MchdStepType.SaveXmlDocFiles in currentMchdStep.step ? 
        currentMchdStep.step.SaveXmlDocFiles.doc_name : "");
    let doc_file = $derived(MchdStepType.SaveXmlDocFiles in currentMchdStep.step ? 
        currentMchdStep.step.SaveXmlDocFiles.doc_file : []);
    let docFileBytes = $derived(new Uint8Array(doc_file));


    let xmlPathSaved = $state("");
    let docPathSaved = $state("");

    let xmlSavePushed = $state(false)
    let docSavePushed = $state(false)

    async function save_xml_file() {
        try {
            xmlSavePushed = true;
            const docPath = await save({
                title: t('Mch_SavXmlDocFil_4'),
                defaultPath: xmlName,
                filters: [{name: t('Mch_SavXmlDocFil_5'), extensions: ["xml"]}]
            });

            if (docPath) {
                await writeFile(docPath, xmlFileBytes);

                console.log("Документ успешно сохранен по пути:", docPath);

                xmlPathSaved = docPath;
                xmlSavePushed = false;

            } else {
                xmlSavePushed = false;
            }
        } catch(err) {
            console.error("XML FILE SAVING ERROR: ", err);
            xmlSavePushed = false;
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
            currentMchdStep.step = nextStep;
        }
    }

    async function save_doc_file() {
        try {
            docSavePushed = true;
            const docPath = await save({
                title: t('Mch_SavXmlDocFil_6'),
                defaultPath: doc_name,
                filters: [{name: t('Mch_SavXmlDocFil_7'), extensions: ["doc"]}]
            });

            if (docPath) {
                await writeFile(docPath, docFileBytes);

                console.log("Документ успешно сохранен по пути:", docPath);

                docPathSaved = docPath;
                docSavePushed = false;

            } else {
                docSavePushed = false;
            }
        } catch(err) {
            console.error("DOC FILE SAVING ERROR: ", err);
            docSavePushed = false;
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
            currentMchdStep.step = nextStep;
        }
    }
</script>



<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="xlsFile">
            {t('Mch_SavXmlDocFil_0')}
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
            {t('Mch_SavXmlDocFil_1')}
        </button>

    </div>
</section>

<section class="w-40">
    <div class="w-v100">
        <label class="label-close" for="xlsFile">
            {t('Mch_SavXmlDocFil_2')}
        </label>
  
        <input
            id="xlsFile"
            type="text"
            value={docPathSaved}
            class="input-gr"
        />
        <button
            type="button"
            class="but-gr"
            onclick={save_doc_file}
            disabled={docSavePushed}
            >
            {t('Mch_SavXmlDocFil_3')}
        </button>
    </div>
</section>
