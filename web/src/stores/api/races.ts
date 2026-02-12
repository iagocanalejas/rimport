import type { Datasource } from '../races'

const BASE_URL = import.meta.env.VITE_BACKEND_BASE_URL || '/api'

export type ScrapedPenalty = {
  disqualification: boolean
  reason: string | null
  penalty: number
}

export type ScrapedParticipant = {
  gender: string
  category: string
  club_name: string
  lane: number | null
  series: number | null
  laps: string[]
  distance: number | null
  handicap: string | null
  retired: boolean
  absent: boolean
  guest: boolean
  participant: string
  penalty: ScrapedPenalty | null

  race?: ScrapedRace
}

export type ScrapedRace = {
  name: string
  date: string
  day: number
  modality: string
  type: string
  league: string | null
  town: string | null
  organizer: string | null
  sponsor: string | null

  normalized_names: [string, number | null][]

  race_ids: string[]
  url: string
  datasource: string
  gender: string | null
  category: string | null

  participants: ScrapedParticipant[]

  race_notes: string | null
  race_laps: string | null
  race_lanes: number | null
  cancelled: boolean
}

async function fetchRaceById(id: string, source: Datasource) {
  const url = `${BASE_URL}/scrape/races?race_id=${encodeURIComponent(id)}&source=${encodeURIComponent(source)}`
  try {
    const response = await fetch(url, { method: 'POST' })
    if (!response.ok) throw new Error(`Failed to fetch race data: ${response.status} ${response.statusText}`)
    console.log(response)
    return (await response.json()) as { scraped: ScrapedRace; matches: ScrapedRace[] }
  } catch (error) {
    console.error('Error fetching race data:', error)
    throw error
  }
}

const RacesService = { fetchRaceById }
export default RacesService
