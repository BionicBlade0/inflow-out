<div align = center>

<img src="./logo.svg" width="750" alt="banner">

*Inflow-Out* is a simple Transportation Network Traffic Volume Balancing tool for traffic operations engineers.

</div>

<div align = justify>

# Introduction
Usually, for a traffic simulation task, data (traffic volume counts) is collected from intersections, freeway diverges, and freeway merges. These groups of data often have disconnects between them as *inflow* may always not be equal to *outflow*. As a result, traffic operations engineers have to painstakingly add or subtract volumes from upstream and downstream areas (called volume balancing) so that equal amounts of vehicles entering from upstream exits downstream. This process is generally required before simulating a transportation network through softwares such as, Synchro and Vistro. *Inflow Out* streamlines this balancing process by analyzing the  UTDF (Universal Traffic Data Format) network.

# How to Generate UTDF Network
- Create a well connected network in Synchro.
- Assign intersection movements with unbalanced volumes.
- Click `File > Save As > Save as type: Comma Delimited (*.csv) > Set File name > Save`.

# How to Use Inflow-Out
- Open *Command Prompt* in the executable directory.
- Execute by `./inflow-out.exe /path/to/your/utdf-network`.
- The output file with balanced volumes will be generated at the same location as the input file.
- This file can directly be read into the Synchro network through `Transfer > Read/Write > UTDF Read Volumes`.

# Caution!!!
- This tool is in alpha. Therefore, breaking changes may occur.
- If your network is not working as intended, first, try to understand the errors and fix the network as necessary. Furthermore, open a github issue, explain the issue, and share the network (if possible). 

</div>