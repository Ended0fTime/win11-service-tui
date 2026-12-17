# Windows 11 Service TUI

TUI to view and manage services in Windows 11. A lightweight alternative to services.msc. <br>
Written in Rust with Anyhow, Ratatui & Crossterm. <br>

Features:
- List all services in the system with their display name, service name, start type, status, description
- Sort by display name, service name, start type or status
- Dedicated searchbar
- Batch actions: Start, Stop, Modify start type
- Preset list of telemetry services 

<br>

The program will prompt for <u>**administrator privileges**</u> as it is a hard requirement to modify services.

<br>

## Layout  

![alt text](docs/image.png)  
  
The UI is functionally split into 3 modes of input: Main, Search, Action.    
Main -> service selection & entering other modes  
Search -> search services by display name  
Action -> select & perform action on selected services  <br>

<br>

## Keybinding  
  
| Mode | Key | Function |
| --- | --- | --- |
| Main | Q / Esc | exit |
|  | Arrow Up | scroll up |
|  | Arrow Down | scroll down |
|  | E & Enter | select service from the list |
|  | R | remove selection (bottom to top) |
|  | F | enter Search mode |
|  | A | enter Action mode |
|  | Z | sort by name (Asc / Desc toggle) |
|  | X | sort by code (Asc / Desc toggle) |
|  | C | sort by start_type (Asc / Desc toggle) |
|  | V | sort by status (Asc / Desc toggle) |
|  | 1 | select batch of telemetry services |
|  | 2 | clear selection |
| Search | Esc | return to Main mode | 
|  | Enter | go to service from the search list or exit if empty |
|  | Any char / symbol | treated as searchbar input |
|  | Arrow Up | scroll up |
|  | Arrow Down | scroll down |
| Action | Q / Esc | return to Main mode |
|  | Enter | execute selected action |
|  | 1 | to Start selected services |
|  | 2 | to Stop selected services |
|  | 3 | to set selected services to Auto |
|  | 4 | to set selected services to Auto (Delayed) |
|  | 5 | to set selected services to Manually Triggered |
|  | 6 | to set selected services to Disabled |

<br>
<br>

Only supported and tested on Windows 11.<br>
Although untested, Windows 10 should be compatible as well.


