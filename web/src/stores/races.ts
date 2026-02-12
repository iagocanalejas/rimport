import { defineStore } from 'pinia'
import RacesService, { type ScrapedRace } from './api/races'
import { ref } from 'vue'

export type Datasource = 'traineras' | 'act' | 'arc' | 'lgt'

export const useRacesStore = defineStore('races', () => {
  const race = ref<ScrapedRace | undefined>()
  const matches = ref<ScrapedRace[]>([])

  async function fetchRaceById(id: string, source: Datasource) {
    const data = await RacesService.fetchRaceById(id, source)
    race.value = data.scraped
    matches.value = data.matches
  }

  return { race, matches, fetchRaceById }
})
