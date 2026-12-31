<div align = center>

<img src="./logo.svg" width="750" alt="banner">

**_Inflow-Out is a simple Transportation Network Traffic Volume Balancing Tool for transportation planners_**

</div>

# Introduction

Oftentimes transportation network simulation tasks require data (traffic volume counts) to be collected from intersections, freeway diverges, and freeway merges within the network. These groups of data generally have disconnects between them as _inflow_ may always not be equal to _outflow_. As a result, transportation planners/traffic operations engineers have to _painstakingly_ add or subtract volumes from upstream and downstream areas (called volume balancing) so that equal number of vehicles entering from upstream exits downstream. This process is generally required before simulating a transportation network through deterministic softwares such as, Synchro and Vistro. _Inflow-Out_ streamlines this balancing process.

# UTDF Network and How to Generate it

UTDF (Universal Traffic Data Format) is a data format used by Synchro and other traffic engineering tools to represent intersection traffic volumes, lane geometry, and signal timing plans. To generate a usable UTDF network-

- Create a well connected network in Synchro.
- Assign unbalanced volumes to movements.
- Click `File > Save As > Save as type: Comma Delimited (*.csv) > Set File name > Save`.

# How to Use Inflow-Out

- Download the executable from the release.
- Open _Terminal/Command Prompt/Powershell_ in the download directory (e.g., `Right click > Open in Terminal`).
- Execute by `./inflow-out.exe /path/to/utdf-network`.
- The output file with balanced volumes will be generated at the same location as the input file.
- This file can directly be read into the Synchro network through `Transfer > Read/Write > UTDF Read Volumes`.

# Caution!!!

- This program is in alpha. Therefore, breaking changes may occur.
- If your network is not working as intended, first, try to understand the displayed errors and fix the network as necessary. Furthermore, open a github issue, explain the issue, and share the network (if possible).
