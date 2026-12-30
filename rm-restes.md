PSRAM has not been tested on hardware: note this in the `hasard-rp` CHANGELOG at the next release. The before/after assembly test remains your best safety net.
Publicly retained ROM modules, as a precaution: if you ever want to remove the remaining ARM variants from `rom_data`, that will be an API change for a dedicated release.
