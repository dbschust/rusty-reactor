## Rusty Reactor
## Author: Daniel Schuster

### Overview
This is a basic simulation of atomic interactions, modeled after a simplified version of
what would occur in a nuclear reactor.

This program uses the `ratatui` crate for rendering particle graphics in a terminal.

### Approximations and Departures from Realism
This program is not meant to be scientifically accurate in all aspects, and it uses 
approximations and simplifications throughout.  In some cases, this is for ease of
programming it, and in some cases it is for UX purposes.  

1. The program is set up to conserve the total "mass" of the system.  This is not realistic, as
in normal nuclear processes there is conversion of mass into energy as well as leakage
through the boundaries of the system.  This conservation of mass in the program is 
designed to allow the system to continually run without resulting in a state where all particles
have disappeared or a state where the number of particles grows uncontrollably.

### Future Work and Improvements
1. Parallelism in the rendering process
