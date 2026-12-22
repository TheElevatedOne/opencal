# bash completion for opencal
_opencal() {
    local cur prev
    cur=${COMP_WORDS[COMP_CWORD]}
    prev=${COMP_WORDS[COMP_CWORD-1]}
    case $prev in
        --profile)
            COMPREPLY=($(compgen -d -- "$cur"))
            return ;;
        --merge|--import|--export)
            compopt -o filenames 2>/dev/null
            COMPREPLY=($(compgen -f -X '!*.@(ics|ical)' -- "$cur") $(compgen -d -- "$cur"))
            return ;;
        --screenshot)
            compopt -o filenames 2>/dev/null
            COMPREPLY=($(compgen -f -- "$cur"))
            return ;;
        --agenda)
            COMPREPLY=($(compgen -W '1 3 7 14 30' -- "$cur"))
            return ;;
        --add-task)
            return ;;
    esac
    if [[ $COMP_CWORD -ge 2 && ${COMP_WORDS[COMP_CWORD-2]} == --screenshot ]]; then
        COMPREPLY=($(compgen -W 'day week month agenda tasks' -- "$cur"))
        return
    fi
    COMPREPLY=($(compgen -W '--background --sync --merge --import --export --agenda --add-task
        --path --self-test --screenshot --profile --help --version' -- "$cur"))
}
complete -F _opencal opencal
