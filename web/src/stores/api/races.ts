import type { Datasource } from '../races'

const BASE_URL = import.meta.env.VITE_BACKEND_BASE_URL || '/api'

// TODO:
export type RaceData = {
  id: string
  name: string
  source: Datasource
}

async function fetchRaceById(id: string, source: Datasource) {
  const url = `${BASE_URL}/races/scrape?id=${encodeURIComponent(id)}&source=${encodeURIComponent(source)}`
  try {
    const response = await fetch(url)
    if (!response.ok) throw new Error(`Failed to fetch race data: ${response.status} ${response.statusText}`)
    return (await response.json()) as RaceData
  } catch (error) {
    console.error('Error fetching race data:', error)
    throw error
  }
}

const RacesService = { fetchRaceById }
export default RacesService
