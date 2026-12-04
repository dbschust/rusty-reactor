## Rusty Reactor
## Daniel Schuster 2026

### Overview
This is a basic simulation of atomic interactions, modeled after a simplified version of
what would occur in a nuclear reactor.  A system of particles interact with each other,
with the following possible interactions that the program models:
1. Elastic Collision
    - Simple "bouncing" of particles off of each other.
2. Absorption
    - A larger particle can absorb a smaller particle of sufficient energy (modeled in
the program using velocity).
3. Fission
    - If a particle reaches a certain size, then it becomes fissile, and splits into
several relatively large fission fragments, and some neutrons (simply very small 
particles in the program).  

### Usage
Run using `cargo run` from the command line.  Once the program is running, you can exit
using the `q` key.  The user interface is written to have a 16x9 display ratio, so it should
look good in a typical rectangular terminal.  The circles for the particles will look stretched
into ovals if the terminal size is far away from a 16x9 ratio - it will still operate normally,
but will look distorted.  
The program will automatically panic and exit with a message if the
system starts to reach an uncontrollable chain reaction.  The inherent randomness of the
starting particles and the reactions means that this point may or may not be reached.
This panic is intended behavior to avoid excessive CPU/Memory usage that could occur.

### Ratatui Graphics
This program uses the `ratatui` crate for rendering graphics in a terminal.  The crate
documentation and examples were a valuable resource I used when implementing this.  
Particles are rendered as colored circles in ratatui, with a delay inserted to create
an approximately 60 frame-per-second display.  A time delta is tracked between frames
to update the positions of particles on each iteration.

### Approximations and Departures from Realism
This program is not meant to be scientifically accurate, and it uses 
approximations and simplifications throughout.  In some cases, this is for ease of
programming it, and in some cases it is for UX purposes.

1. The interactions in the program ignore many of the other forms of radiation that
are emitted in nuclear interactions, most notably the gamma radiation that occurs in
fission and some absorptions.

2. The program is set up to attempt to maintain a relatively stable condition, with
the rate of particles being created and absorbed staying similar. Changes in the 
number of particles and the program constants will affect whether the system
ends up in an uncontrolled chain reaction or fizzles out to a standstill.  One of
these cases will typically happen eventually in the program, while a real reactor
would use a form of feedback to maintain steady-state conditions (criticality).

3. Any real system has leakage of particles from the reactor boundaries (that would
then be blocked by radiation shielding).  I did not model any chance of leakage
into this program, and instead particles will always bounce off the boundary walls.

4. The sizes of particles are not meant to be realistic in ratio.  In real life,
it is typically only some of the most massive elements that are unstable enough to
reliably undergo induced fission.  In the program, particles simply grow through
absorption to an arbitrary size above which they are considered fissile. 

### Program Structure and Lessons Learned
This program generally follows a very object-oriented design philosophy.  It seemed
the most intuitive when working with collections of discrete particles, but did
present its own challenges.  One difficulty was the need for a particle to be
able to indicate its status to the collection object (Area).  I wanted to keep the
logic for particle interactions within the Particle struct, but had to then add
a field to it to indicate the status of the particle to the Area containing it.
This works decently well, but feels a little hacky in some places.  For instance,
when a particle is absorbed or fissions and needs to be removed, it has to
indicate this via its status, then wait for the collection to check the status
on the next iteration and remove it.  This means there is a small possibility for
particles to cause further interactions before they get removed, and the greater the
number of total particles, the greater this possibility is.

### Future Work and Improvements
1. Adding parallelism in the rendering process for improved efficiency.
2. Adding more functionality to the user interface, including:
    - Controls to slow down or speed up the animation.
    - Displaying and handling errors inside the UI, and allowing restart of the system,
instead of the current method of using a panic.
    - Making a more visually interesting fission process, potentially animating
a split of the fissioning particle.
    - Controls to add or remove particles while the system is running.
3. Adding an automatic feedback mechanism to allow the system to continue running in
a steady state condition indefinitely without getting out of control or fading away.
