## Feature Description

This doc describes how we will interact with NPCs (crabs). This will involve enabling a chat interface to communicate them, as well as intelligent communication 
on the part of of crabs

## Essential system properties

* pressing the T key when near an NPC should create a chat tab. There should be a multi-line text input for typing your requests, as well as a chat log which displays the crab responses. 
* The NPC discussion should be powered by an LLM. We should enable a conversation using an llm. For now, let's just use open AI. use dotenv to load a .env file, which will provide an OAI_KEY environment variable you should read the key from to authenticate requests.

* NPCs should support two animations - and idle animation that already exists, and a working animation. This will indicate that the npc is working on a quest.

* pressing Q should open a "new quest" dialogue. This should pop up a little yellow exclamation mark over the player character's head, and open a multi line input where the user can input the quest description. Pressing enter should spawn a new NPC somewhere in the room (ensure it is not too close to other ncp characters), and have it say something like "I'll get on that!", and put the NPC in "working" mode

For any dialogue boxes, pressing ESC should return the user back to the base game state.

