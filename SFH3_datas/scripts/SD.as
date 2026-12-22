package
{
   import flash.net.SharedObject;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   public class SD
   {
      
      public static var sound:Boolean;
      
      public static var music:Boolean;
      
      public static var voices:Boolean;
      
      public static var graphQual:uint;
      
      public static var graphPart:uint;
      
      public static var graphLights:Boolean;
      
      public static var graphGlow:Boolean;
      
      public static var screenShake:Boolean;
      
      public static var screenBlood:Boolean;
      
      public static var blood:uint;
      
      public static var rightclick:uint;
      
      public static var achOb:Object;
      
      public static var achievements:Array;
      
      public static var stages:Array;
      
      public static var uniqueClasses:Array;
      
      public static var bpClasses:Array;
      
      public static var bpOwned:Array;
      
      public static var bpBuilt:Array;
      
      public static var heroes:Vector.<UnitInfo>;
      
      public static var squad:Array;
      
      public static var items:Vector.<Array>;
      
      public static var funds:int;
      
      public static var day:int;
      
      public static var storeItems:Array;
      
      public static var storeOrder:Array;
      
      public static var justHired:Boolean;
      
      public static var lastDaily:String;
      
      public static var gotAkq:Boolean;
      
      public static var mapItem:Array;
      
      public static var storeItem:*;
      
      public static var heroItem:*;
      
      public static var workshopItem:*;
      
      public static var bpOther:Array;
      
      public static var curStage:int;
      
      public static var curDiff:int;
      
      public static var saveLocation:String;
      
      public static var saveList:Array;
      
      public static var randRarity:Array;
      
      public static var randAiRarity:Array;
      
      public static var randStoreRarity:Array;
      
      public static var randHighRarity:Array;
      
      public static var squadCode:String;
      
      public static var squadCodeTot:int;
      
      public static var autoShowAd:Boolean;
      
      public static var soloTired:Number;
      
      public static var selHero:int = 0;
      
      public function SD()
      {
         super();
      }
      
      public static function Init() : void
      {
         var i:uint = 0;
         saveList = [];
         mapItem = [];
         saveList.push("sound","music","voices","graphQual","graphLights","graphGlow","graphPart","screenShake","screenBlood","blood","rightclick");
         saveList.push("funds","stages","achievements","achOb");
         saveList.push("bpClasses","bpOwned","bpBuilt","uniqueClasses","gotAkq");
         saveList.push("mapItem","storeItem","workshopItem");
         saveList.push("heroes","squad","items","funds","day","storeItems","storeOrder","justHired","lastDaily");
         randRarity = [];
         i = 0;
         while(i < 13)
         {
            randRarity.push(4);
            i++;
         }
         i = 0;
         while(i < 30)
         {
            randRarity.push(0);
            i++;
         }
         i = 0;
         while(i < 10)
         {
            randRarity.push(1);
            i++;
         }
         i = 0;
         while(i < 5)
         {
            randRarity.push(2);
            i++;
         }
         i = 0;
         while(i < 1)
         {
            randRarity.push(3);
            i++;
         }
         randAiRarity = [];
         i = 0;
         while(i < 16)
         {
            randAiRarity.push(0);
            i++;
         }
         i = 0;
         while(i < 8)
         {
            randAiRarity.push(1);
            i++;
         }
         i = 0;
         while(i < 4)
         {
            randAiRarity.push(2);
            i++;
         }
         i = 0;
         while(i < 2)
         {
            randAiRarity.push(3);
            i++;
         }
         randStoreRarity = [];
         i = 0;
         while(i < 9)
         {
            randStoreRarity.push(4);
            i++;
         }
         i = 0;
         while(i < 25)
         {
            randStoreRarity.push(0);
            i++;
         }
         i = 0;
         while(i < 12)
         {
            randStoreRarity.push(1);
            i++;
         }
         i = 0;
         while(i < 7)
         {
            randStoreRarity.push(2);
            i++;
         }
         i = 0;
         while(i < 2)
         {
            randStoreRarity.push(3);
            i++;
         }
         randHighRarity = [];
         i = 0;
         while(i < 8)
         {
            randHighRarity.push(1);
            i++;
         }
         i = 0;
         while(i < 4)
         {
            randHighRarity.push(2);
            i++;
         }
         i = 0;
         while(i < 1)
         {
            randHighRarity.push(3);
            i++;
         }
         saveLocation = "SFH3_SO_RFJJj3545jhH";
         newGame();
         loadGame();
      }
      
      public static function newGame() : void
      {
         var i:uint = 0;
         var j:uint = 0;
         trace("=== New Game ===");
         mapItem = [];
         sound = true;
         music = true;
         voices = true;
         graphQual = 1;
         graphLights = false;
         graphGlow = true;
         graphPart = 2;
         screenShake = true;
         screenBlood = false;
         blood = 2;
         rightclick = 0;
         gotAkq = false;
         achievements = [];
         achOb = {};
         uniqueClasses = [];
         justHired = false;
         bpClasses = [0];
         achOb.classes = bpClasses.length;
         curDiff = 1;
         curStage = 0;
         stages = [0];
         squad = [0];
         heroes = new Vector.<UnitInfo>();
         items = new Vector.<Array>();
         heroes.push(Stats_Classes.newHero("","starter1"));
         for(i = 0; i < 11; i++)
         {
            items.push([]);
            if(Main.DEBUGMODE)
            {
               for(j = 0; j < 24; j++)
               {
                  items[i].push(new GunInfo(UT.randEl(Stats_Guns.typeAr[i]).id,UT.irand(1,1)));
               }
            }
         }
         items.push([]);
         if(Main.DEBUGMODE)
         {
            for(j = 0; j < 20; j++)
            {
               items[11].push(UT.randEl(Stats_Perks.weapAr).id);
            }
         }
         items.push([]);
         if(Main.DEBUGMODE)
         {
            for(j = 0; j < 20; j++)
            {
               items[12].push(UT.randEl(Stats_Perks.armorAr).id);
            }
         }
         bpOwned = [];
         bpBuilt = [];
         bpOther = [];
         for(i = 0; i < Stats_Guns.itemAr.length; i++)
         {
            if(Stats_Guns.itemAr[i].type <= 10)
            {
               if(Stats_Guns.itemAr[i].extra.bp)
               {
                  bpBuilt.push(i);
               }
               else
               {
                  bpOther.push(i);
               }
            }
         }
         storeOrder = [0,1,2,3,4,5,6,7,8,9,10,11,12];
         UT.shuffle(storeOrder);
         createStore();
         day = 1;
         funds = 400;
      }
      
      public static function checkDaily() : Boolean
      {
         var date:Date = new Date();
         return lastDaily == date.getUTCDate() + "-" + date.getUTCMonth();
      }
      
      public static function saveDaily() : void
      {
         var date:Date = new Date();
         lastDaily = date.getUTCDate() + "-" + date.getUTCMonth();
      }
      
      public static function saveGame() : void
      {
         var i:* = undefined;
         trace("-- Saving game");
         var data:Object = convertToObject();
         if(AGI.enabled && AGI.isConnected())
         {
            AGI.save(data);
         }
         var so:SharedObject = SharedObject.getLocal(saveLocation,"/");
         for(i in data)
         {
            so.data[i] = data[i];
         }
         so.flush();
         so.close();
      }
      
      public static function loadGame() : void
      {
         trace("-- Preparing to Load");
         var so:SharedObject = SharedObject.getLocal(saveLocation,"/");
         var data:Object = so.data;
         so.flush();
         so.close();
         if(data.savedBefore)
         {
            loadFromObject(data);
         }
         if(AGI.enabled && AGI.isConnected())
         {
            AGI.load();
         }
         curStage = stages.length - 1;
      }
      
      public static function loadAGIGame(data:Object) : void
      {
         if(!data.savedBefore)
         {
            newGame();
         }
         else
         {
            loadFromObject(data);
         }
      }
      
      public static function convertToObject() : Object
      {
         var j:int = 0;
         var k:int = 0;
         var data:Object = {};
         for(var i:uint = 0; i < saveList.length; i++)
         {
            switch(saveList[i])
            {
               case "mapItem":
                  data.mapItem = [];
                  if(!mapItem)
                  {
                     mapItem = [];
                  }
                  for(j = 0; j < mapItem.length; j++)
                  {
                     if(mapItem[j] is GunInfo)
                     {
                        data.mapItem.push(mapItem[j].createObject());
                     }
                     else
                     {
                        data.mapItem.push(mapItem[j]);
                     }
                  }
                  break;
               case "storeItem":
               case "workshopItem":
                  if(SD[saveList[i]] is GunInfo)
                  {
                     data[saveList[i]] = SD[saveList[i]].createObject();
                  }
                  else
                  {
                     data[saveList[i]] = SD[saveList[i]];
                  }
                  break;
               case "heroes":
                  data.heroes = [];
                  for(j = 0; j < heroes.length; j++)
                  {
                     data.heroes.push(heroes[j].createObject());
                  }
                  break;
               case "items":
                  data.items = [];
                  for(j = 0; j < items.length; j++)
                  {
                     data.items.push([]);
                     for(k = 0; k < items[j].length; k++)
                     {
                        if(j <= 10)
                        {
                           data.items[j].push(items[j][k].createObject());
                        }
                        else
                        {
                           data.items[j].push(items[j][k]);
                        }
                     }
                  }
                  break;
               case "storeItems":
                  data.storeItems = [];
                  for(j = 0; j < storeItems.length; j++)
                  {
                     if(storeItems[j] is GunInfo)
                     {
                        data.storeItems.push(storeItems[j].createObject());
                     }
                     else
                     {
                        data.storeItems.push(storeItems[j]);
                     }
                  }
                  break;
               default:
                  data[saveList[i]] = SD[saveList[i]];
            }
         }
         data.savedBefore = true;
         return data;
      }
      
      public static function loadFromObject(data:Object) : void
      {
         var j:int = 0;
         var k:int = 0;
         for(var i:uint = 0; i < saveList.length; i++)
         {
            trace("Loading:",saveList[i],"=",data[saveList[i]]);
            switch(saveList[i])
            {
               case "mapItem":
                  mapItem = [];
                  for(j = 0; j < data.mapItem.length; j++)
                  {
                     if(!(data.mapItem[j] is String) && !(data.mapItem[j] is Number))
                     {
                        mapItem.push(GunInfo.loadObject(data.mapItem[j]));
                     }
                     else
                     {
                        mapItem.push(data.mapItem[j]);
                     }
                  }
                  break;
               case "storeItem":
               case "workshopItem":
                  if(SD[saveList[i]] is GunInfo)
                  {
                     data[saveList[i]] = SD[saveList[i]].createObject();
                  }
                  else
                  {
                     data[saveList[i]] = SD[saveList[i]];
                  }
                  break;
               case "heroes":
                  heroes = new Vector.<UnitInfo>();
                  for(j = 0; j < data.heroes.length; j++)
                  {
                     heroes.push(UnitInfo.loadObject(data.heroes[j]));
                  }
                  break;
               case "items":
                  items = new Vector.<Array>();
                  for(j = 0; j < data.items.length; j++)
                  {
                     items.push([]);
                     for(k = 0; k < data.items[j].length; k++)
                     {
                        if(j <= 10)
                        {
                           items[j].push(GunInfo.loadObject(data.items[j][k]));
                        }
                        else
                        {
                           items[j].push(data.items[j][k]);
                        }
                     }
                  }
                  break;
               case "storeItems":
                  storeItems = [];
                  for(j = 0; j < data.storeItems.length; j++)
                  {
                     if(!(data.storeItems[j] is String))
                     {
                        storeItems.push(GunInfo.loadObject(data.storeItems[j]));
                     }
                     else
                     {
                        storeItems.push(data.storeItems[j]);
                     }
                  }
                  break;
               default:
                  SD[saveList[i]] = data[saveList[i]];
            }
         }
      }
      
      public static function createStore() : void
      {
         storeItems = [];
         createStoreRow(12);
      }
      
      public static function createStoreRow(amt:int) : void
      {
         var idNum:int = 0;
         var item:* = undefined;
         var lvl:int = 0;
         var highestLvL:int = getHighestLevel();
         for(var i:uint = 0; i < amt; i++)
         {
            idNum = storeOrder.pop();
            if(!storeOrder.length)
            {
               storeOrder = [0,1,2,3,4,5,6,7,8,9,10,11,12];
               UT.shuffle(storeOrder);
               trace("--- New Order ---");
            }
            if(idNum <= 10)
            {
               lvl = UT.irand(highestLvL - 4,highestLvL);
               if(lvl < 1)
               {
                  lvl = 1;
               }
               item = new GunInfo(Stats_Guns.getRandomGunId(idNum),lvl,UT.randEl(randStoreRarity));
            }
            else if(idNum == 11)
            {
               item = UT.randEl(Stats_Perks.weapAr).id;
            }
            else if(idNum == 12)
            {
               item = UT.randEl(Stats_Perks.armorAr).id;
            }
            storeItems.unshift(item);
         }
      }
      
      public static function nextStoreRow() : void
      {
         if(storeItems.length < 12)
         {
            createStoreRow(12 - storeItems.length);
         }
         else
         {
            storeItems.pop();
            storeItems.pop();
            createStoreRow(2);
         }
      }
      
      public static function getHighestLevel() : int
      {
         var lvl:int = 0;
         for(var i:int = 0; i < heroes.length; i++)
         {
            if(heroes[i].level > lvl)
            {
               lvl = int(heroes[i].level);
            }
         }
         return lvl;
      }
      
      public static function createSquadCode() : void
      {
         var i:uint = 0;
         var unitInfo:UnitInfo = null;
         var guy:String = null;
         var gun:GunInfo = null;
         var perk:String = null;
         squadCodeTot = 0;
         var str:String = "";
         for(i = 0; i < SD.squad.length; i++)
         {
            if(squad[i] >= 0)
            {
               unitInfo = heroes[squad[i]];
               guy = "";
               trace(i,1);
               guy += cc(Stats_Classes.itemOb[unitInfo.cls].i);
               guy += cc(unitInfo.level);
               trace(i,2);
               guy += cc(Stats_Perks.itemOb[unitInfo.flaw].iType);
               guy += cc(Stats_Perks.itemOb[unitInfo.streak].iType);
               trace(i,3);
               guy += cc(unitInfo.getEquippedPerk(0).iType);
               guy += cc(unitInfo.getEquippedPerk(1).iType);
               guy += cc(unitInfo.getEquippedPerk(2).iType);
               trace(i,4);
               if(unitInfo.primary)
               {
                  gun = unitInfo.primary;
               }
               else
               {
                  gun = Stats_Classes.getDefaultWeapon(unitInfo.cls,"primary");
               }
               guy += cc(gun.stats.i);
               guy += cc(gun.olevel);
               guy += cc(gun.rarity);
               trace(i,5);
               if(unitInfo.secondary)
               {
                  gun = unitInfo.secondary;
               }
               else
               {
                  gun = Stats_Classes.getDefaultWeapon(unitInfo.cls,"secondary");
               }
               guy += cc(gun.stats.i);
               guy += cc(gun.olevel);
               guy += cc(gun.rarity);
               trace(i,6);
               perk = unitInfo.weaponMod ? unitInfo.weaponMod : "none";
               guy += cc(Stats_Perks.itemOb[perk].iType);
               perk = unitInfo.armorMod ? unitInfo.armorMod : "none";
               guy += cc(Stats_Perks.itemOb[perk].iTypeArmor);
               trace(i,7);
               guy += cc(unitInfo.face);
               guy += cc(unitInfo.skin);
               guy += cc(unitInfo.hair);
               guy += cc(unitInfo.color);
               guy += cc(int(unitInfo.head / 10));
               guy += cc(unitInfo.head % 10);
               guy += cc(int(unitInfo.body / 10));
               guy += cc(unitInfo.body % 10);
               str += guy;
            }
         }
         var totFlipped:* = 10000 - squadCodeTot;
         var totStr:String = "" + totFlipped;
         if(totFlipped < 100)
         {
            totStr = "00" + totFlipped;
         }
         if(totFlipped < 1000)
         {
            totStr = "0" + totFlipped;
         }
         var squadAmtCode:String = "";
         for(i = 0; i < 4; i++)
         {
            squadAmtCode += cc(parseInt(totStr.charAt(i)),false);
         }
         trace("Total",squadCodeTot,totFlipped,totStr,squadAmtCode);
         var squadSize:int = 0;
         for(i = 0; i < SD.squad.length; i++)
         {
            if(SD.squad[i] >= 0)
            {
               squadSize++;
            }
         }
         squadCode = "SFH3[" + cc(squadSize,false) + squadAmtCode + str + "]";
         squadCode = UT.replaceString(squadCode,"<","!");
         trace("== Squadcode",squadCode);
      }
      
      public static function readSquadCode(code:String) : Boolean
      {
         var numCode:int = 0;
         var i:uint = 0;
         var tempCC:int = 0;
         var unitInfo:UnitInfo = null;
         var val1:int = 0;
         var val2:int = 0;
         code = UT.replaceString(code,"!","<");
         trace("Reading",code);
         if(code.length < 10)
         {
            trace("Reading failed","code too small");
            return false;
         }
         code = code.substring(5,code.length - 1);
         trace("Stripped Code",code);
         var squadAmt:int = cc2(code,0,false);
         trace("squadAmt",squadAmt);
         if(!UT.between(squadAmt,1,5))
         {
            trace("Reading failed","Squad amount is not 1-5");
            return false;
         }
         var str:String = "";
         for(i = 0; i < 4; i++)
         {
            str += cc2(code,1 + i,false);
         }
         numCode = 10000 - parseInt(str);
         trace("flippedCode",parseInt(str),10000 - parseInt(str),numCode);
         if((code.length - 5) / squadAmt != 23)
         {
            trace("Reading failed","Hero code size",(code.length - 5) / squadAmt,"is not 23.","(" + code.length + " - 5) / " + squadAmt);
            return false;
         }
         squadCodeTot = 0;
         MatchSettings.qmSquadCodeBots = [];
         for(i = 0; i < squadAmt; i++)
         {
            str = code.substr(5 + 23 * i,23);
            unitInfo = new UnitInfo();
            unitInfo.cls = Stats_Classes.itemAr[cc2(str,0)].id;
            unitInfo.level = cc2(str,1);
            unitInfo.flaw = Stats_Perks.flawAr[cc2(str,2)].id;
            unitInfo.streak = Stats_Perks.streakAr[cc2(str,3)].id;
            unitInfo.perks = [];
            tempCC = cc2(str,4);
            unitInfo.perks.push([tempCC >= 0 ? Stats_Perks.perkAr[tempCC].id : "none","none",1]);
            tempCC = cc2(str,5);
            unitInfo.perks.push([tempCC >= 0 ? Stats_Perks.perkAr[tempCC].id : "none","none",1]);
            tempCC = cc2(str,6);
            unitInfo.perks.push([tempCC >= 0 ? Stats_Perks.perkAr[tempCC].id : "none","none",1]);
            unitInfo.primary = new GunInfo(Stats_Guns.itemAr[cc2(str,7)].id,cc2(str,8),cc2(str,9),true);
            unitInfo.secondary = new GunInfo(Stats_Guns.itemAr[cc2(str,10)].id,cc2(str,11),cc2(str,12),true);
            tempCC = cc2(str,13);
            unitInfo.weaponMod = tempCC >= 0 ? Stats_Perks.weapAr[tempCC].id : null;
            tempCC = cc2(str,14);
            unitInfo.armorMod = tempCC >= 0 ? Stats_Perks.armorAr[tempCC].id : null;
            unitInfo.face = cc2(str,15);
            unitInfo.skin = cc2(str,16);
            unitInfo.hair = cc2(str,17);
            unitInfo.color = cc2(str,18);
            val1 = cc2(str,19);
            val2 = cc2(str,20);
            unitInfo.head = val1 * 10 + val2;
            val1 = cc2(str,21);
            val2 = cc2(str,22);
            unitInfo.body = val1 * 10 + val2;
            unitInfo.InitStats();
            trace("SQUAD",unitInfo.level,unitInfo.health,unitInfo.primary.level);
            MatchSettings.qmSquadCodeBots.push(unitInfo);
         }
         trace("== Squadcode after reading",numCode,squadCodeTot);
         if(numCode != squadCodeTot)
         {
            trace("Reading failed",numCode,squadCodeTot,"do not match");
            return false;
         }
         return true;
      }
      
      private static function cc(num:int, add:Boolean = true) : String
      {
         if(add)
         {
            squadCodeTot += num;
         }
         return String.fromCharCode(num + 36);
      }
      
      private static function cc2(code:String, spot:int, add:Boolean = true) : int
      {
         var num:int = code.charCodeAt(spot) - 36;
         if(add)
         {
            squadCodeTot += num;
            trace("CC2:",spot,num,squadCodeTot);
         }
         return num;
      }
      
      public static function playSFH1() : void
      {
         var useArmor:Boolean = false;
         if(Main.SPONSORSITE)
         {
            useArmor = Main.ARMORFIRST;
         }
         else
         {
            useArmor = UT.coinFlip(true,false);
         }
         if(useArmor)
         {
            navigateToURL(new URLRequest("http://armorgames.com/play/13367/strike-force-heroes"));
         }
         else
         {
            navigateToURL(new URLRequest("http://www.notdoppler.com/strikeforceheroes.php?ref=sfh2"));
         }
      }
      
      public static function urlSky9Games(_intro:Boolean = false) : void
      {
         if(new Date().getTime() < new Date(2016,4,1).getTime())
         {
            navigateToURL(new URLRequest("http://knightsquestgame.com/"),"_blank");
         }
         else
         {
            navigateToURL(new URLRequest("http://www.sky9games.com"),"_blank");
         }
      }
      
      public static function urlArmor(_intro:Boolean = false) : void
      {
         navigateToURL(new URLRequest("http://armor.ag/MoreGames"),"_blank");
      }
      
      public static function urlNotDoppler(_intro:Boolean = false) : void
      {
         navigateToURL(new URLRequest("http://www.notdoppler.com/?ref=strikeforceheroes3"),"_blank");
      }
      
      public static function urlTwitter() : void
      {
         navigateToURL(new URLRequest("https://twitter.com/sky9games"),"_blank");
      }
      
      public static function urlYoutube() : void
      {
         navigateToURL(new URLRequest("https://www.youtube.com/user/JouceTin"),"_blank");
      }
      
      public static function urlFacebook() : void
      {
         if(new Date().getTime() < new Date(2016,4,1).getTime())
         {
            navigateToURL(new URLRequest("https://www.facebook.com/knightsquestgame"),"_blank");
         }
         else
         {
            navigateToURL(new URLRequest("https://www.facebook.com/pages/Sky9Games/501553356589353"),"_blank");
         }
      }
      
      public static function urlAkq() : void
      {
         if(new Date().getTime() < new Date(2015,9,1).getTime())
         {
            navigateToURL(new URLRequest("https://www.youtube.com/watch?v=l68IslwRe34"),"_blank");
         }
         else
         {
            navigateToURL(new URLRequest("http://knightsquestgame.com/"),"_blank");
         }
      }
      
      public static function urlPhone() : void
      {
         navigateToURL(new URLRequest("http://goo.gl/odr2a0"),"_blank");
      }
      
      public static function urlPad() : void
      {
         navigateToURL(new URLRequest("http://goo.gl/VH8Kcm"),"_blank");
      }
   }
}

