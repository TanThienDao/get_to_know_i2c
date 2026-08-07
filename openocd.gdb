#Connect to gdb remote server
target extended-remote localhost:3333

# Initialize the monitoring so iprintln! macro output
# is sent from the ITM port to itm.log
monitor tpiu config internal itm.log uart false 8000000

# Enable the ITM stimilus port 0 for output
monitor itm port 0 on

# Load will flash the code
load

# Enable demangle asm name on disassembly
set print asm-demangle on

# Enable pretty printing of Rust types
set print pretty on

# Disable style sources as the default colors can be hard to read
set style source off

# Set a Breakpoint at the main function, aka entry
break main

# Set a breakpoint at the DefaultHandler, which is the entry point for all exceptions
break DefaultHandler

# Set a breakpoint at the HardFault handler, which is the entry point for all hard faults
break HardFault

# Continue running until we hit the main breakpoint
continue

# Step from the  trampoline code in entry into main
step