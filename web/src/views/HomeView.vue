<template>
  <main class="bg-gray-900 min-h-screen">
    <search-component :barHeightClass="searchBarHeight" @search="search" />

    <pre v-if="race">{{ JSON.stringify(race, null, 2) }}</pre>
  </main>
</template>

<script setup lang="ts">
import SearchComponent from '@/components/SearchComponent.vue'
import { useRacesStore, type Datasource } from '@/stores/races'
import { storeToRefs } from 'pinia'
import { computed } from 'vue'

const racesStore = useRacesStore()
const { race } = storeToRefs(racesStore)

const searchBarHeight = computed(() => (!race.value ? 'min-h-screen' : 'h-auto'))

async function search(data: { source: Datasource; race_id: string }) {
  // TODO: loading indicator
  await racesStore.fetchRaceById(data.race_id, data.source)
}
</script>
