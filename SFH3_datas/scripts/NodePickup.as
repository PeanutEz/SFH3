package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3066")]
   public class NodePickup extends MovieClip
   {
      
      public var rim:MovieClip;
      
      public var game:Game;
      
      public var id:String;
      
      private var spawnTime:uint;
      
      public var taken:uint = 0;
      
      private var yRot:uint = 0;
      
      public function NodePickup()
      {
         super();
         var tstr:Array = name.split("_");
         this.id = tstr[0];
         this.spawnTime = Number(tstr[1]);
         switch(this.id)
         {
            case "ammo":
            case "ammobig":
               gotoAndStop("yellow");
               break;
            case "armor":
            case "armorbig":
               gotoAndStop("white");
               break;
            case "health":
            case "healthbig":
               gotoAndStop("green");
               break;
            default:
               this.id = this.id.substring(1);
               gotoAndStop("none");
         }
      }
      
      public function EnterFrame() : void
      {
         if(this.game.destroyed)
         {
            return;
         }
         if(!this.taken)
         {
            this.yRot += 5;
            this.game.bitscreen.paint(x + this.game.arena.x + rotation * 0.5,y + this.game.arena.y - 30 - UT.yMoveToRot(this.yRot,4),true,"pickups0",this.id);
            alpha = 1;
            if(this.rim)
            {
               this.rim.play();
            }
         }
         else
         {
            --this.taken;
            alpha = 0.5;
            if(this.rim)
            {
               this.rim.stop();
            }
         }
      }
      
      public function getPickup(_unit:Unit) : void
      {
         var amt:Number = NaN;
         switch(this.id)
         {
            case "health":
               if(_unit.human)
               {
                  SH.playSound(S_Heal);
               }
               if(_unit.human && _unit.status.hpCur / _unit.status.hpMax <= 0.25)
               {
                  Stats_Achievements.checkAchVariable("health",1);
               }
               amt = _unit.status.hpMax * 0.5;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.status.heal(amt);
               break;
            case "healthbig":
               if(_unit.human)
               {
                  SH.playSound(S_Heal);
               }
               if(_unit.human && _unit.status.hpCur / _unit.status.hpMax <= 0.25)
               {
                  Stats_Achievements.checkAchVariable("health",1);
               }
               amt = _unit.status.hpMax;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.status.heal(amt);
               break;
            case "armor":
               if(_unit.human)
               {
                  SH.playSound(S_Equip);
               }
               if(_unit.human && _unit.status.arCur == 0)
               {
                  Stats_Achievements.checkAchVariable("armor",1);
               }
               amt = _unit.status.arMax * 0.5;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.status.repair(amt);
               break;
            case "armorbig":
               if(_unit.human)
               {
                  SH.playSound(S_Equip);
               }
               if(_unit.human && _unit.status.arCur == 0)
               {
                  Stats_Achievements.checkAchVariable("armor",1);
               }
               amt = _unit.status.arMax;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.status.repair(amt);
               break;
            case "ammo":
               if(_unit.unitInfo.skills.energy)
               {
                  return;
               }
               if(_unit.human)
               {
                  SH.playSound(S_Ammo);
               }
               if(_unit.human && _unit.gun.curGun.spareAmmo / _unit.gun.curGun.spareMax <= 0.25)
               {
                  Stats_Achievements.checkAchVariable("ammo",1);
               }
               amt = 0.5;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.gun.addAmmo(amt);
               break;
            case "ammobig":
               if(_unit.unitInfo.skills.energy)
               {
                  return;
               }
               if(_unit.human)
               {
                  SH.playSound(S_Ammo);
               }
               if(_unit.human && _unit.gun.curGun.spareAmmo / _unit.gun.curGun.spareMax <= 0.25)
               {
                  Stats_Achievements.checkAchVariable("ammo",1);
               }
               amt = 1;
               if(_unit.unitInfo.skills.pickup1)
               {
                  amt *= _unit.unitInfo.skills.pickup1;
               }
               if(_unit.unitInfo.skills.pickup0)
               {
                  amt *= _unit.unitInfo.skills.pickup0;
               }
               _unit.gun.addAmmo(amt);
         }
         this.taken = this.spawnTime * 30;
      }
   }
}

