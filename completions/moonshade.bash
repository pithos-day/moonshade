# bash completion for moonshade

_moonshade() {
    local cur=${COMP_WORDS[COMP_CWORD]}
    local prev=${COMP_WORDS[COMP_CWORD - 1]}

    case $prev in
        -l | --layer)
            COMPREPLY=($(compgen -W 'background bottom top overlay' -- "$cur"))
            return
            ;;
        -o | --output | -f | --fps | -s | --scale | -m | --memory)
            return
            ;;
    esac

    if [[ $cur == -* ]]; then
        COMPREPLY=($(compgen -W '-o --output -f --fps -s --scale -l --layer -m --memory -p --perf -h --help -v --version' -- "$cur"))
        return
    fi

    # Offer directories and wallpaper files first. If there are none, offer all files.
    local IFS=$'\n'
    local all=($(compgen -f -- "$cur"))
    local wallpapers=() path
    for path in "${all[@]}"; do
        if [[ -d $path ]]; then
            wallpapers+=("$path")
            continue
        fi
        case $path in
            *.lua | *.glsl | *.frag | *.[zZ][iI][pP]) wallpapers+=("$path") ;;
        esac
    done
    compopt -o filenames 2>/dev/null
    if ((${#wallpapers[@]} > 0)); then
        COMPREPLY=("${wallpapers[@]}")
    else
        COMPREPLY=("${all[@]}")
    fi
}

complete -F _moonshade moonshade
