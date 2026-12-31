# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
_beonux_preview() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W '-h --help --help-all --help-gapplication' -- "$word")
}
complete -o default -F _beonux_preview beonux-preview
