---
aside: false
---

<script setup>
import ConfigBuilder from '../.vitepress/theme/ConfigBuilder.vue'
</script>

# Build a configuration file

## Draft a configuration from past conversations {#ai-prompt}

Paste this prompt into an AI assistant that can access your past conversations.

```text
Use the past conversations you can access and the references below to
propose a jafix configuration in TOML that fits my writing preferences.

Configuration https://mjunya.com/jafix/en/configuration
Rules https://mjunya.com/jafix/en/rules
Rule options https://mjunya.com/jafix/en/rule-options
```

## Select rules in the builder {#select-rules}

Select presets and rules to update the TOML preview. Copy the TOML into a configuration file or download it and save it in the location shown.
Use the switches under **Show rules** to see only enabled or disabled rules.

<ConfigBuilder />

Run `jafix rules` in the project where you want to use the file to confirm which rules are enabled. See the [configuration guide](./configuration.md) for rule options and dictionary settings.
