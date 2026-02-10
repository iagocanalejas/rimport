import { defineStore } from 'pinia'
import RacesService from './api/races'

export type Datasource = 'traineras' | 'act' | 'arc' | 'lgt'

export const useRacesStore = defineStore('races', () => {
  async function fetchRaceById(id: string, source: Datasource) {
    return await RacesService.fetchRaceById(id, source)
  }

  return { fetchRaceById }
})
