import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
import type { Lang } from '$lib/models/MainManager/MainManager.svelte';

export const LangDict = {
	Ru: {
		DataDbLo1: "пример",
		BtnSave: "Сохранить",
	},
	En: {
		DataDbLo1: "example",
		BtnSave: "Save",
	}
} as const satisfies Record<Lang, Record<string, string>>;


export type DictKey = keyof typeof LangDict['Ru'];


export function t(id: DictKey): string {
	return LangDict[pageManager.lang][id] ?? id;
}