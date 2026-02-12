<template>
  <div class="flex flex-col items-center justify-center w-full px-4 py-10" :class="barHeightClass">
    <div
      class="relative flex items-center w-full max-w-2xl bg-gray-800 border border-gray-700 rounded-full shadow-2xl transition-all duration-300 focus-within:ring-4 focus-within:ring-blue-900/30 focus-within:border-blue-500"
    >
      <select
        v-model="datasource"
        class="h-full py-4 pl-6 pr-2 text-sm font-medium text-gray-300 bg-transparent border-r border-gray-700 rounded-l-full outline-none hover:bg-gray-700/50 cursor-pointer appearance-none"
      >
        <option value="traineras" class="bg-gray-800">TRAINERAS</option>
        <option value="act" class="bg-gray-800">ACT</option>
        <option value="lgt" class="bg-gray-800">LGT</option>
        <option value="arc" class="bg-gray-800">ARC</option>
      </select>

      <input
        type="text"
        v-model.trim="searchString"
        :placeholder="`Search by ID`"
        @keyup.enter="search"
        class="grow py-4 pl-4 pr-16 bg-transparent outline-none text-gray-100 placeholder:text-gray-500"
      />

      <button
        type="button"
        @click="search"
        aria-label="Search"
        class="absolute right-2 p-3 text-gray-400 hover:text-blue-400 transition-colors"
      >
        <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
            d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
          />
        </svg>
      </button>
    </div>

    <p class="mt-4 text-sm text-gray-500">
      Press
      <kbd class="px-1.5 py-0.5 font-sans font-semibold text-gray-300 bg-gray-800 border border-gray-600 rounded-md">
        Enter
      </kbd>
      to search
    </p>
  </div>
</template>

<script setup lang="ts">
import type { Datasource } from '@/stores/races'
import { ref, type Ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

defineProps({ barHeightClass: { type: String, default: 'min-h-screen' } })

const emits = defineEmits(['search'])

const searchString: Ref<string> = ref('')
const datasource: Ref<Datasource> = ref('traineras')

onBeforeRouteLeave(() => {
  searchString.value = ''
})

function search() {
  if (!searchString.value.trim()) return
  emits('search', { source: datasource.value, race_id: searchString.value })
}
</script>
