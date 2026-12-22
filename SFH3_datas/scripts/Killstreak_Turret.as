package
{
   public class Killstreak_Turret extends Killstreak
   {
      
      private var sub:String;
      
      private var followSpd:Number;
      
      private var rot:Number;
      
      public var mov:Movement;
      
      private var yVel:Number = 0;
      
      private var active:Boolean;
      
      private var laserX:Number;
      
      private var laserY:Number;
      
      public function Killstreak_Turret(_game:Game, _unit:*, _timer:uint, _id:String)
      {
         super(_game,_unit,_timer,_id,true);
         if(unit.unitInfo.extra.permaStreak)
         {
            timer = 9999999;
         }
         if(_id == "turret")
         {
            MC = new Turret();
         }
         if(_id == "sentry")
         {
            MC = new Sentry();
         }
         game.unitCont.addChild(MC);
         MC.x = x = unit.x;
         MC.y = y = unit.y;
         setText(MC);
         this.followSpd = UT.rand(0.2,0.4);
         shootTimer = UT.irand(0,25);
         this.rot = 0;
         this.mov = new Movement(null);
         this.active = false;
         this.laserX = x;
         this.laserY = y - 40;
      }
      
      public function EnterFrame() : void
      {
         var candidates:Array = null;
         var i:uint = 0;
         var canHit:Boolean = false;
         var dist:Number = NaN;
         var d:uint = 0;
         var rotTo:Number = NaN;
         if(!this.active)
         {
            this.yVel += 1;
            if(this.yVel > 25)
            {
               this.yVel = 25;
            }
            y += this.yVel;
            if(hitTestWall(0,2))
            {
               while(hitTestWall(0,2))
               {
                  y = y - 1;
               }
               this.active = true;
               MC.gotoAndPlay(2);
               game.playScreenSound(S_Deploy,x,y);
            }
            MC.y = y;
            return;
         }
         ++fc;
         if(fc < 33)
         {
            return;
         }
         ++shootTimer;
         if(fc % 20 == 0)
         {
            candidates = [];
            for(i = 0; i < game.units.length; i++)
            {
               if(game.units[i] != unit)
               {
                  if(!game.units[i].dead)
                  {
                     if(!(Boolean(unit.team) && unit.team == game.units[i].team))
                     {
                        if(game.units[i].status.sInvis != 1)
                        {
                           if(!game.units[i].status.sSpawn)
                           {
                              dist = UT.getDist(x,y,game.units[i].x,game.units[i].y);
                              if(dist < gun.range * 10)
                              {
                                 candidates.push({
                                    "dist":dist,
                                    "unit":game.units[i],
                                    "rot":UT.getRotation(x,y,game.units[i].x,game.units[i].y)
                                 });
                              }
                           }
                        }
                     }
                  }
               }
            }
            for(i = 0; i < candidates.length; i++)
            {
               canHit = true;
               d = 0;
               while(canHit && d < candidates[i].dist)
               {
                  if(hitTestWall(UT.xMoveToRot(candidates[i].rot,d),UT.yMoveToRot(candidates[i].rot,d) - 40))
                  {
                     canHit = false;
                  }
                  d += 20;
               }
               if(!canHit)
               {
                  candidates.splice(i,1);
                  i--;
               }
            }
            if(candidates.length)
            {
               candidates.sortOn("dist",Array.NUMERIC);
               target = candidates[0].unit;
            }
            else
            {
               target = null;
               this.laserX = x;
               this.laserY = y - 40;
            }
         }
         if(target)
         {
            this.laserX += (target.x - this.laserX) * 0.5;
            this.laserY += (target.y - 40 - this.laserY) * 0.5;
            game.lineCont.graphics.lineStyle(1,16711680,0.5);
            game.lineCont.graphics.moveTo(x,y - 40);
            game.lineCont.graphics.lineTo(this.laserX,this.laserY);
            rotTo = UT.getRotation(x,y - 40,target.x,target.y - 35);
            if(Math.abs(this.rot - rotTo) > 5)
            {
               this.rot += UT.rotateDirection(this.rot,rotTo) * 6;
            }
            else
            {
               this.rot = rotTo;
            }
            if(Boolean(target.dead) || UT.getDist(x,y,target.x,target.y) > gun.range * 10)
            {
               target = null;
            }
         }
         else
         {
            this.laserX += (x - this.laserX) * 0.7;
            this.laserY += (y - 40 - this.laserY) * 0.7;
         }
         MC.head.rotation = this.rot;
         var rps:Number = gun.shootDelay;
         if(unit.unitInfo.skills.turret1)
         {
            rps *= unit.unitInfo.skills.turret1;
         }
         if(Boolean(target) && shootTimer > rps)
         {
            shootTimer = 0;
            game.playScreenSound(gun.shotSound,x,y);
            if(gun.multiShots)
            {
               i = 0;
               while(i < gun.multiShots)
               {
                  game.bullets.push(new gun.cls(game,unit,this.rot + UT.rand(-5,5),x,y - 40,5,gun,{"noUnit":true}));
                  i++;
               }
            }
            else
            {
               game.bullets.push(new gun.cls(game,unit,this.rot + UT.rand(-5,5),x,y - 40,5,gun,{"noUnit":true}));
            }
            MC.head.gotoAndPlay(2);
            unit.game.createParticle(x,y + MC.head.y,"shell",0,{
               "rot":MC.head.rotation - 90,
               "flip":false
            },"shell",gun.effShell);
         }
         if(Boolean(unit.dead) || fc >= timer)
         {
            this.end();
         }
      }
      
      override public function end(_forceEnd:Boolean = true) : void
      {
         if(_forceEnd)
         {
            unit.endKillstreak();
         }
         if(MC)
         {
            game.unitCont.removeChild(MC);
         }
         game.killstreaks.splice(game.killstreaks.indexOf(this),1);
         game.createEffect(x,y - 20,"explosionSmall");
         game.playScreenSound(S_rocketExplode,x,y);
      }
   }
}

