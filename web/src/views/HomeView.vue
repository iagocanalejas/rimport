<template>
  <main class="bg-gray-900 min-h-screen">
    <search-component @search="search" />
  </main>
</template>

<script setup lang="ts">
import SearchComponent from '@/components/SearchComponent.vue'
import { useRacesStore, type Datasource } from '@/stores/races'

const racesStore = useRacesStore()

async function search(data: { source: Datasource; race_id: string }) {
  const race = await racesStore.fetchRaceById(data.race_id, data.source)
  console.log(race)
}
</script>
