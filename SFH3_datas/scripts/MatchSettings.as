package
{
   import flash.display.MovieClip;
   
   public class MatchSettings
   {
      
      public static var qmMap:String;
      
      public static var qmMode:String;
      
      public static var qmScore:uint;
      
      public static var qmMod:String;
      
      public static var qmTeams:Boolean;
      
      public static var qmDiff:int;
      
      public static var qmEnemies:int;
      
      public static var qmAiBots:Boolean;
      
      public static var qmLevel:int;
      
      public static var qmSquadCodeBots:Array;
      
      public static var preCutSong:*;
      
      public static var preCutFrames:Array;
      
      public static var postCutSong:*;
      
      public static var postCutFrames:Array;
      
      public static var useMap:Object;
      
      public static var useMode:String;
      
      public static var useClassOnly:String;
      
      public static var useScore:uint;
      
      public static var useMod:String;
      
      public static var useBots:Array;
      
      public static var useTeams:Boolean;
      
      public static var useExtra:Object;
      
      public static var useFlag:String;
      
      public static var useSong:*;
      
      public static var matchType:int;
      
      public static var heroNames:Array;
      
      public static var evilNames:Array;
      
      private var game:Game;
      
      private var initiated:Boolean;
      
      private var team0:Array;
      
      public var team1:Array;
      
      public var team2:Array;
      
      public var team1score:int;
      
      public var team2score:int;
      
      private var fc:uint = 0;
      
      public function MatchSettings(_game:Game)
      {
         super();
         this.game = _game;
      }
      
      public static function Init() : void
      {
         heroNames = [];
         heroNames.push("Rodriguez","Volkov","Kafka","Thompson","Al Jabbar","Menendez","Mendoza","Smith","Smythe","Fisk","Assad","Liebowitz","Trung","Tran","Chang","Yan","Toulouse","Pushkin","Torn","Cage","Vasquez","Kidd","Alistair","Crimson","Blazkowicz","Bull","Wallace","Kane","Bison","Blair","Junior","Fury","Falcon","Olimar","Payne","Johnson","De Leon","Threepwood","Touchdown","Silverberg","Redfield","Strife","Raynor","Bosconovich","Jay","Kong","Gordo","Edgeworth","Everett","Da Firenze","Lombardi","McCloud","Long","West","Garrett","Howard","Freeman","Haggar","Mishima","Honda","Yagami","Jago","Masters","Kennedy","Lao","Law","Layton","LeChuck","Cohen","Mac","Fenix","Marston","Miles","Spencer","Bellic","Tobias","Funke","Bluth","Simpson","Miyamoto","Wright","Philips","Pitt","Chi","Price");
         evilNames = [];
         evilNames.push("KwikPain","GameKultist","Mc Swagger","Gen. Raxon","Pvt. Jael","Roxxar","Sheep","Poseidon","Medic of Vietnam","Sgt. Sledge","Pickle","Idan01","Thrax","Xap","Mir","Labraxadores","Bedomp","Math-E-Matic","Masterfish","Juice_Box","Sundalo37","Jo Jo","Rocky","Black Mage","Jacob");
         evilNames.push("Belle","Golgomot","MegaMrBob","Aswanson","KidBuuSmells101","Slicer","The Celt Viking","Caboose","Womble","elite commando","Gen. Ducko","NoobKiller","Vagueshade","Millennium","GS_Ourous","Dark123456789");
         evilNames.push("Kairosh","Captain Pwn","Your Cat","Juice-Box","Zetaprime","Platinum123","Col_Mukund","Fortytwopercent");
         evilNames.push("J.A. Prufrock","T. Lannister","P. North","S. Claus","M. Corleone","C.F. Kane","Pvt. Pile","T. Stark","E. Bachmann","G.R.R. Martin","Mischief","Pvt. Whitman","W. White","A. Ripburger","E.S. Blofeld");
         evilNames.push("Saint","Morde","Garen","PeeWee","Tiny","Bravo","Johnson","MrMatrix","Jeepers","Polly","Donut","Raze");
         evilNames.push("MaestroRage","WaterFlame","sonicmega");
         qmMap = Stats_Maps.mapOrder[0];
         qmMode = "tdm";
         qmTeams = true;
         qmScore = 10;
         qmMod = "none";
         qmDiff = 3;
         qmEnemies = 5;
         qmAiBots = true;
      }
      
      public static function setupMatch() : void
      {
         var i:int = 0;
         var mission:Stats_Missions = null;
         var unit:UnitInfo = null;
         var lvl:int = 0;
         useExtra = {};
         useFlag = "flag";
         useSong = null;
         for(i = 0; i < SD.squad.length; i++)
         {
            if(SD.squad[i] >= 0)
            {
               SD.heroes[SD.squad[i]].extra = {};
            }
         }
         SD.soloTired = 1;
         switch(matchType)
         {
            case 0:
               mission = Stats_Missions.itemAr[SD.curStage];
               useMap = Stats_Maps.getMap(mission.map);
               useMode = mission.mode;
               useScore = mission.score;
               useMod = "";
               useTeams = Stats_Misc.getGameMode(useMode).teams;
               if(mission.song)
               {
                  useSong = mission.song;
               }
               if(mission.extra)
               {
                  useExtra = mission.extra;
               }
               for(i = 0; i < SD.squad.length; i++)
               {
                  if(SD.squad[i] == -1)
                  {
                     SD.soloTired += 0.2;
                  }
               }
               trace("Tired Unbonus",SD.soloTired);
               useBots = [];
               for(i = 0; i < SD.squad.length; i++)
               {
                  if(SD.squad[i] >= 0)
                  {
                     unit = SD.heroes[SD.squad[i]];
                     if(useTeams)
                     {
                        unit.team = 1;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     if(mission.squadExtra)
                     {
                        unit.extra = mission.squadExtra;
                     }
                     useBots.push(unit);
                  }
               }
               if(mission.units)
               {
                  for(i = 0; i < mission.units.length; i++)
                  {
                     lvl = UT.clamp(Math.round(Stats_Misc.getLevelReq(SD.curStage,SD.curDiff) * UT.rand(0.8,1.2)),1,Stats_Misc.maxLvl + 5);
                     if(mission.extra.raiseLvl)
                     {
                        lvl += mission.extra.raiseLvl;
                     }
                     if(mission.units[i].extra.raiseLvl)
                     {
                        lvl += mission.units[i].extra.raiseLvl;
                     }
                     mission.units[i].setupLevelStats(lvl);
                     if(useTeams)
                     {
                        mission.units[i].team = 2;
                     }
                     else
                     {
                        mission.units[i].team = 0;
                     }
                     if(mission.units[i].extra.team != undefined)
                     {
                        mission.units[i].team = mission.units[i].extra.team;
                     }
                     useBots.push(mission.units[i]);
                  }
               }
               else
               {
                  for(i = 0; i < mission.team2; i++)
                  {
                     unit = Stats_Classes.newHero(UT.randEl(Stats_Classes.classesBasic),"enemy");
                     lvl = UT.clamp(Math.round(Stats_Misc.getLevelReq(SD.curStage,SD.curDiff) * UT.rand(0.8,1.2)),1,Stats_Misc.maxLvl + 5);
                     if(mission.extra.raiseLvl)
                     {
                        lvl += mission.extra.raiseLvl;
                     }
                     unit.setupLevelStats(lvl);
                     if(useTeams)
                     {
                        unit.team = 2;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     useBots.push(unit);
                  }
               }
               break;
            case 2:
               mission = Stats_Missions.daily;
               useMap = Stats_Maps.getMap(mission.map);
               useMode = mission.mode;
               useScore = mission.score;
               useMod = "";
               useTeams = Stats_Misc.getGameMode(useMode).teams;
               useBots = [];
               for(i = 0; i < SD.squad.length; i++)
               {
                  if(SD.squad[i] >= 0)
                  {
                     unit = SD.heroes[SD.squad[i]];
                     if(useTeams)
                     {
                        unit.team = 1;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     useBots.push(unit);
                  }
               }
               for(i = 0; i < mission.team2; i++)
               {
                  unit = Stats_Classes.newHero(Stats_Classes.itemAr[UT.randEl(SD.bpClasses)].id,"enemy");
                  lvl = UT.clamp(Math.round(Stats_Misc.getLevelReq(SD.curStage,SD.curDiff) + UT.rand(1,2)),1,Stats_Misc.maxLvl + 5);
                  unit.setupLevelStats(lvl);
                  if(useTeams)
                  {
                     unit.team = 2;
                  }
                  else
                  {
                     unit.team = 0;
                  }
                  useBots.push(unit);
               }
               break;
            case 1:
               useMap = Stats_Maps.getMap(qmMap);
               useMode = qmMode;
               useScore = qmScore;
               useMod = qmMod;
               useTeams = qmTeams;
               useBots = [];
               for(i = 0; i < SD.squad.length; i++)
               {
                  if(SD.squad[i] >= 0)
                  {
                     unit = SD.heroes[SD.squad[i]];
                     if(useTeams)
                     {
                        unit.team = 1;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     useBots.push(unit);
                  }
               }
               if(qmAiBots)
               {
                  for(i = 0; i < qmEnemies; i++)
                  {
                     unit = Stats_Classes.newHero(UT.randEl(Stats_Classes.classesAll),"enemy");
                     lvl = UT.clamp(qmLevel * UT.rand(0.8,1.2),1,Stats_Misc.maxLvl + 5);
                     unit.setupLevelStats(lvl);
                     if(useTeams)
                     {
                        unit.team = 2;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     useBots.push(unit);
                  }
               }
               else
               {
                  for(i = 0; i < qmSquadCodeBots.length; i++)
                  {
                     unit = qmSquadCodeBots[i];
                     unit.name = "EnemySquad " + (i + 1);
                     if(useTeams)
                     {
                        unit.team = 2;
                     }
                     else
                     {
                        unit.team = 0;
                     }
                     useBots.push(unit);
                  }
                  AGI.submitQuest("custom");
               }
         }
      }
      
      public function Init() : void
      {
         var i:uint = 0;
         this.initiated = true;
         if(!MatchSettings.useTeams)
         {
            this.team0 = this.game.units.concat();
            this.game.hud.setScoreBar(this.game.player.team,this.game.player.pscore,this.game.units[1].team,this.game.units[1].pscore);
         }
         else
         {
            this.team1 = [];
            this.team2 = [];
            for(i = 0; i < this.game.units.length; i++)
            {
               this["team" + this.game.units[i].team].push(this.game.units[i]);
            }
            this.game.hud.setScoreBar(1,0,2,0);
         }
         this.updateScores();
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         ++this.fc;
         if(MatchSettings.useMode == "dom" && this.fc % (30 * 3) == 0)
         {
            for(i = 0; i < this.game.arena.holdpoints.length; i++)
            {
               if(this.game.arena.holdpoints[i].curTeam)
               {
                  ++this.game.arena.holdpoints[i].unitCaptured.pscore;
               }
            }
            this.updateScores();
         }
      }
      
      public function updateTeams() : void
      {
         var i:uint = 0;
         var _team1:Array = [];
         var _team2:Array = [];
         for(i = 0; i < this.team1.length; i++)
         {
            if(this.team1[i].team == 1)
            {
               _team1.push(this.team1[i]);
            }
            else if(this.team1[i].team == 2)
            {
               _team2.push(this.team1[i]);
            }
         }
         for(i = 0; i < this.team2.length; i++)
         {
            if(this.team2[i].team == 1)
            {
               _team1.push(this.team2[i]);
            }
            else if(this.team2[i].team == 2)
            {
               _team2.push(this.team2[i]);
            }
         }
         this.team1 = _team1;
         this.team2 = _team2;
      }
      
      public function updateScores() : void
      {
         var i:uint = 0;
         if(!this.initiated)
         {
            return;
         }
         var bestScore:* = null;
         switch(useMode)
         {
            case "dm":
            case "gg":
            case "zom":
            case "one":
               for(i = 0; i < this.team0.length; i++)
               {
                  if(!this.team0[i].human && (!bestScore || this.team0[i].pscore > bestScore.pscore))
                  {
                     bestScore = this.team0[i];
                  }
                  if(this.team0[i].pscore >= useScore)
                  {
                     this.team0[i].pscore = useScore;
                     this.game.endGame(this.team0[i].human);
                  }
               }
               this.game.hud.setScoreBar(this.game.player.team,this.game.player.pscore,bestScore.team,bestScore.pscore);
               break;
            case "tdm":
            case "tgg":
            case "dom":
            case "ctf":
               this.team1.sortOn("pscore",Array.NUMERIC | Array.DESCENDING);
               this.team2.sortOn("pscore",Array.NUMERIC | Array.DESCENDING);
               this.team1score = 0;
               i = 0;
               while(i < this.team1.length)
               {
                  this.team1score += this.team1[i].pscore;
                  i++;
               }
               this.team2score = 0;
               i = 0;
               while(i < this.team2.length)
               {
                  this.team2score += this.team2[i].pscore;
                  i++;
               }
               if(this.team1score >= useScore)
               {
                  this.team1score = useScore;
                  this.game.endGame(true);
               }
               else if(this.team2score >= useScore)
               {
                  this.team2score = useScore;
                  this.game.endGame(false);
               }
               this.game.hud.setScoreBar(1,this.team1score,2,this.team2score);
         }
      }
      
      public function showScores(MC:MovieClip) : void
      {
         var i:uint = 0;
         var first:uint = 0;
         var second:uint = 0;
         var _y:Number = 0;
         MC.addChild(new ScoreBar(_y,null,"top"));
         if(!useTeams)
         {
            this.team0.sortOn("pscore",Array.NUMERIC | Array.DESCENDING);
            for(i = 0; i < this.team0.length; i++)
            {
               if(!this.team0[i].unitInfo.extra.noSpawn)
               {
                  MC.addChild(new ScoreBar(_y = _y + 20,this.team0[i]));
               }
            }
         }
         else
         {
            this.team1.sortOn("pscore",Array.NUMERIC | Array.DESCENDING);
            this.team2.sortOn("pscore",Array.NUMERIC | Array.DESCENDING);
            this.team1score = 0;
            i = 0;
            while(i < this.team1.length)
            {
               this.team1score += this.team1[i].pscore;
               i++;
            }
            this.team2score = 0;
            i = 0;
            while(i < this.team2.length)
            {
               this.team2score += this.team2[i].pscore;
               i++;
            }
            if(this.team1score > useScore)
            {
               this.team1score = useScore;
            }
            if(this.team2score > useScore)
            {
               this.team2score = useScore;
            }
            if(this.team1score >= this.team2score)
            {
               first = 1;
               second = 2;
            }
            else
            {
               first = 2;
               second = 1;
            }
            MC.addChild(new ScoreBar(_y = _y + 20,null,"team" + first + "_player",(first == 1 ? "Blue" : "Orange") + " Team",this["team" + first + "score"]));
            for(i = 0; i < this["team" + first].length; i++)
            {
               if(!this["team" + first][i].unitInfo.extra.noSpawn)
               {
                  MC.addChild(new ScoreBar(_y = _y + 20,this["team" + first][i]));
               }
            }
            MC.addChild(new ScoreBar(_y = _y + 20,null,"team" + second + "_player",(second == 1 ? "Blue" : "Orange") + " Team",this["team" + second + "score"]));
            for(i = 0; i < this["team" + second].length; i++)
            {
               if(!this["team" + second][i].unitInfo.extra.noSpawn)
               {
                  MC.addChild(new ScoreBar(_y = _y + 20,this["team" + second][i]));
               }
            }
         }
      }
   }
}

