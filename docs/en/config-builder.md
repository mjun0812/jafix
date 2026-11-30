---
aside: false
---

<script setup>
import ConfigBuilder from '../.vitepress/theme/ConfigBuilder.vue'
</script>

# Build a configuration file

Select presets and rules to update the TOML preview. Copy the TOML into a configuration file or download it and save it in the location shown.
Use the switches under **Show rules** to see only enabled or disabled rules.

<ConfigBuilder />

Run `jafix rules` in the project where you want to use the file to confirm which rules are enabled. See the [configuration guide](./configuration.md) for rule options and dictionary settings.
