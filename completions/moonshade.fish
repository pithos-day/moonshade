# fish completion for moonshade

complete -c moonshade -f
complete -c moonshade -s o -l output -x -d 'Draw only on this output'
complete -c moonshade -s f -l fps -x -d 'Upper limit of the frame rate'
complete -c moonshade -s s -l scale -x -d 'Render scale, from 0.25 to 2'
complete -c moonshade -s l -l layer -x -a 'background bottom top overlay' -d 'Layer to draw on'
complete -c moonshade -s m -l memory -x -d 'Memory limit in MiB, 0 for no limit'
complete -c moonshade -s p -l perf -d 'Print the load to standard error every second'
complete -c moonshade -s h -l help -d 'Print the usage and exit'
complete -c moonshade -s v -l version -d 'Print the name and the version and exit'
# __fish_complete_suffix lists the matching files first, then directories and other files.
complete -c moonshade -k -a '(__fish_complete_suffix .lua .glsl .frag .{z,Z}{i,I}{p,P})'
