package
{
   public class Bullet
   {
      
      protected var game:Game;
      
      protected var unit:Unit;
      
      protected var stats:Stats_Guns;
      
      public var remove:Boolean;
      
      protected var rotation:Number;
      
      protected var x:Number;
      
      protected var y:Number;
      
      protected var ox:Number;
      
      protected var oy:Number;
      
      protected var xVel:Number;
      
      protected var yVel:Number;
      
      private var isProjectile:Boolean;
      
      protected var hitType:String;
      
      protected var hitObject:*;
      
      protected var curDist:Number;
      
      protected var maxDist:Number;
      
      protected var dmgMod:Number;
      
      protected var extra:Object;
      
      public function Bullet(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:uint, _gun:Stats_Guns, _isProjectile:Boolean, _extra:Object = null)
      {
         var i:uint = 0;
         super();
         this.game = _game;
         this.unit = _unit;
         if(_extra)
         {
            this.extra = _extra;
         }
         else
         {
            this.extra = {};
         }
         this.dmgMod = this.extra.dmgMod ? Number(this.extra.dmgMod) : 1;
         this.stats = _gun;
         this.isProjectile = _isProjectile;
         this.curDist = 0;
         this.maxDist = (this.extra.range ? this.extra.range : this.stats.range) + UT.irand(-3,3);
         this.maxDist *= 10;
         if(this.extra.noMove)
         {
            this.xVel = 0;
            this.yVel = 0;
         }
         else
         {
            this.rotation = _rotation;
            if(!this.extra.noUnit)
            {
               this.x = _x + UT.xMoveToRot(this.rotation + 90 * (this.unit.MC.scaleX > 0 ? 1 : -1),this.stats.yOff * this.unit.scale);
               this.y = _y + UT.yMoveToRot(this.rotation + 90 * (this.unit.MC.scaleX > 0 ? 1 : -1),this.stats.yOff * this.unit.scale);
            }
            else
            {
               this.x = _x;
               this.y = _y;
            }
            this.xVel = UT.xMoveToRot(this.rotation,10);
            this.yVel = UT.yMoveToRot(this.rotation,10);
            for(i = 0; i <= _dist; i++)
            {
               this.x += this.xVel * 0.5;
               this.y += this.yVel * 0.5;
               if(this.hitObject = this.hitTestAll())
               {
                  break;
               }
            }
         }
         this.ox = this.x;
         this.oy = this.y;
         if(this.stats.effShoot)
         {
            this.game.createEffect(this.ox,this.oy,this.stats.effShoot);
         }
      }
      
      protected function doHitEffect(_force:Boolean = false) : void
      {
         var i:uint = 0;
         var rotDiff:Number = NaN;
         var rot:* = undefined;
         if(!this.hitType)
         {
            if(!_force)
            {
               return;
            }
            this.hitType = "wall";
         }
         if(Boolean(this.hitType) && Boolean(this.stats.extra.bounceShots))
         {
            if(this.hitType == "unit")
            {
               this.hitObject.status.damage(this.stats.dmg * this.dmgMod,this.unit,this.stats,this.extra);
            }
            this.x -= this.xVel * 3;
            this.y -= this.yVel * 3;
            i = 0;
            while(i < this.stats.extra.bounceShots)
            {
               this.unit.game.bullets.push(new Stats_Guns.itemOb["bouncer"].cls(this.unit.game,this.unit,UT.rand(0,360),this.x,this.y,0,"bouncer"));
               i++;
            }
            if(this.isProjectile)
            {
               this.removeMe();
            }
            return;
         }
         if(this.hitType == "unit")
         {
            if(!this.stats.isMelee && (Boolean(this.hitObject.status.sReflect) || Boolean(this.hitObject.unitInfo.skills.deflect) && Boolean(Math.random() < this.hitObject.unitInfo.skills.deflect)))
            {
               rotDiff = this.hitObject.aimRoation - UT.getRotation(this.hitObject.x,this.hitObject.y,this.x,this.y);
               if(Math.abs(rotDiff) < 100)
               {
                  if(this.extra.reflect)
                  {
                     return;
                  }
                  rot = UT.rotBounceOff(this.rotation,this.x - this.xVel * 10,this.y - this.yVel * 10,this.hitObject.x,this.hitObject.y - 10);
                  this.unit.game.bullets.push(new this.stats.cls(this.unit.game,this.hitObject,rot + UT.rand(-10,10),this.x,this.y,0,this.stats,{"reflect":this.unit}));
                  if(this.isProjectile)
                  {
                     this.removeMe();
                  }
                  this.game.playScreenSound(UT.randEl([S_Reflect1,S_Reflect2,S_Reflect3]),this.x,this.y);
                  this.game.createEffect(this.x,this.y,"bulletspark");
               }
            }
            if(!this.hitObject.status.sSpawn && !this.stats.noBlood)
            {
               if(Boolean(this.extra.shielded) || Boolean(this.hitObject.status.arCur))
               {
                  this.game.createEffect(this.x,this.y,"bulletspark");
               }
               else if(SD.blood)
               {
                  this.game.createEffect(this.x,this.y,"bloodmist");
               }
            }
            if(this.isProjectile)
            {
               this.x -= this.xVel;
               this.y -= this.yVel;
               if(!this.stats.extra.pierce)
               {
                  this.removeMe();
               }
            }
            else
            {
               this.x -= this.xVel * 0.5;
               this.y -= this.yVel * 0.5;
            }
            if(this.stats.effHit)
            {
               this.game.createEffect(this.x,this.y,this.stats.effHit);
            }
            if(this.stats.splash)
            {
               this.extra.hitX = this.x;
               this.extra.hitY = this.y;
            }
            this.hitObject.status.damage(this.stats.dmg * this.dmgMod,this.unit,this.stats,this.extra);
         }
         if(this.hitType == "corpse")
         {
            if(SD.blood)
            {
               this.game.createEffect(this.x,this.y,"bloodmist");
            }
            if(this.isProjectile)
            {
               this.x -= this.xVel;
               this.y -= this.yVel;
               if(!this.stats.extra.pierce)
               {
                  this.removeMe();
               }
            }
            if(this.stats.effHit)
            {
               this.game.createEffect(this.x,this.y,this.stats.effHit);
            }
            if(this.stats.splash)
            {
               this.extra.hitX = this.x;
               this.extra.hitY = this.y;
            }
            this.game.physWorld.hitCorpse(this.hitObject,this.unit,this.stats,this.extra);
         }
         if(this.hitType == "wall")
         {
            if(this.isProjectile)
            {
               this.x -= this.xVel;
               this.y -= this.yVel;
               if(!this.stats.extra.burrow)
               {
                  this.removeMe();
               }
               else
               {
                  this.extra.burrowMult = 2;
                  this.yVel -= this.stats.params[2] * 0.1;
               }
            }
            if(!this.stats.extra.burrow)
            {
               if(this.stats.effHit)
               {
                  this.game.createEffect(this.x,this.y,this.stats.effHit);
               }
            }
            else
            {
               this.game.createEffect(this.x,this.y,"mud_splash");
            }
            switch(this.hitObject)
            {
               case "":
               case "ff0000":
                  break;
               case "ffff20":
                  if(this.unit.human && Math.random() < this.stats.fire)
                  {
                     Stats_Achievements.setAchievement("secret3");
                  }
                  break;
               case "00ffff":
                  break;
               case "993300":
                  if(SD.graphPart)
                  {
                     this.game.createEffect(this.x,this.y,"mud_splash");
                  }
                  break;
               case "670067":
               case "6699ff":
                  break;
               case "ffffff":
                  if(SD.graphPart)
                  {
                     this.game.createEffect(this.x,this.y,"snowSplash");
                  }
                  break;
               case "006600":
                  this.game.createEffect(this.x,this.y,"leaf_splash");
                  i = 0;
                  while(i < SD.graphPart)
                  {
                     this.game.createParticle(this.x + UT.rand(-10,10),this.y,"leaf",null,"leaves","leaf" + UT.irand(1,4));
                     i++;
                  }
            }
         }
         if(this.hitType == "killstreak")
         {
            this.game.createEffect(this.x,this.y,"bulletspark");
            if(this.isProjectile)
            {
               this.x -= this.xVel;
               this.y -= this.yVel;
               if(!this.stats.extra.pierce)
               {
                  this.removeMe();
               }
            }
            else
            {
               this.x -= this.xVel * 0.5;
               this.y -= this.yVel * 0.5;
            }
            if(this.stats.effHit)
            {
               this.game.createEffect(this.x,this.y,this.stats.effHit);
            }
            if(this.stats.splash)
            {
               this.extra.hitX = this.x;
               this.extra.hitY = this.y;
            }
            this.hitObject.damage(this.stats.dmg * this.dmgMod,this.unit,this.stats,this.extra);
         }
         if(this.stats.hitSound)
         {
            this.unit.game.playScreenSound(this.stats.hitSound,this.x,this.y);
         }
         this.checkSplash();
      }
      
      protected function hitTestAll(offX:Number = 0, offY:Number = 0, physObject:Boolean = false) : *
      {
         var i:uint = 0;
         var unitXl:Number = NaN;
         var unitXr:Number = NaN;
         var unitHead:Number = NaN;
         var unitNeck:Number = NaN;
         var unitHeadCrouch:Number = NaN;
         var unitNeckCrouch:Number = NaN;
         var hitPart:uint = 0;
         var _pixel:uint = this.game.arena.wall.getPixel32(this.x + offX,this.y + offY);
         if(Boolean(!this.unit.status.sWallhack && !physObject) && Boolean(_pixel) && _pixel.toString(16).substring(0,2) == "ff")
         {
            this.hitType = "wall";
            return _pixel.toString(16).substring(2);
         }
         for(i = 0; i < this.game.units.length; i++)
         {
            if(this.game.units[i] != this.unit)
            {
               if(!this.game.units[i].dead)
               {
                  if(!(Boolean(this.unit.team) && this.unit.team == this.game.units[i].team))
                  {
                     unitXl = this.game.units[i].x - 13 * this.game.units[i].scale;
                     unitXr = 26 * this.game.units[i].scale;
                     unitHead = 78 * this.game.units[i].scale;
                     unitNeck = 64 * this.game.units[i].scale;
                     unitHeadCrouch = 50 * this.game.units[i].scale;
                     unitNeckCrouch = 38 * this.game.units[i].scale;
                     hitPart = 0;
                     if(!this.game.units[i].mov.crouching)
                     {
                        if(!UT.inBox(this.x,this.y,unitXl,this.game.units[i].y - unitHead,unitXr,unitHead))
                        {
                           continue;
                        }
                        if(UT.inBox(this.x,this.y,unitXl,this.game.units[i].y - unitNeck,unitXr,unitNeck))
                        {
                           hitPart = 1;
                        }
                        else
                        {
                           hitPart = 2;
                        }
                     }
                     else
                     {
                        if(!UT.inBox(this.x,this.y,unitXl,this.game.units[i].y - unitHeadCrouch,unitXr,unitHeadCrouch))
                        {
                           continue;
                        }
                        if(UT.inBox(this.x,this.y,unitXl,this.game.units[i].y - unitNeckCrouch,unitXr,unitNeckCrouch))
                        {
                           hitPart = 1;
                        }
                        else
                        {
                           hitPart = 2;
                        }
                     }
                     if(hitPart == 1)
                     {
                        this.hitType = "unit";
                        if(this.stats.splash >= 80)
                        {
                           this.extra.splashDirect = true;
                        }
                        return this.game.units[i];
                     }
                     if(hitPart == 2)
                     {
                        if(UT.getPosNegSign(this.unit.x - this.game.units[i].x) != this.game.units[i].MC.scaleX)
                        {
                           this.extra.assassin = 1.5;
                        }
                        this.extra.headMult = 1.5;
                        this.hitType = "unit";
                        if(this.stats.splash >= 80)
                        {
                           this.extra.splashDirect = true;
                        }
                        return this.game.units[i];
                     }
                  }
               }
            }
         }
         for(i = 0; i < this.game.physWorld.actors.length; i++)
         {
            if(UT.getDist(this.x,this.y,this.game.physWorld.actors[i].rdBody.GetDefinition().userData.x,this.game.physWorld.actors[i].rdBody.GetDefinition().userData.y) < 30)
            {
               this.hitType = "corpse";
               return this.game.physWorld.actors[i];
            }
         }
         for(i = 0; i < this.game.killstreaks.length; i++)
         {
            if(this.game.killstreaks[i].shootable)
            {
               if(this.game.killstreaks[i].unit != this.unit)
               {
                  if(!(Boolean(this.unit.team) && this.game.killstreaks[i].unit.team == this.unit.team))
                  {
                     if(UT.inBox(this.x,this.y,this.game.killstreaks[i].x - 15,this.game.killstreaks[i].y - 55,30,55))
                     {
                        this.hitType = "killstreak";
                        return this.game.killstreaks[i];
                     }
                  }
               }
            }
         }
         this.hitType = "";
         return null;
      }
      
      protected function hitTestWall(offX:Number = 0, offY:Number = 0) : Boolean
      {
         var _pixel:uint = this.game.arena.wall.getPixel32(this.x + offX,this.y + offY);
         return Boolean(_pixel) && _pixel.toString(16).substring(0,2) == "ff" && _pixel.toString(16).substring(2).indexOf("00000") == -1;
      }
      
      protected function checkSplash() : void
      {
         var _rot:Number = NaN;
         var _pixel:uint = 0;
         if(!this.stats.splash)
         {
            return;
         }
         var splashSize:Number = this.stats.splash;
         for(var i:uint = 0; i < this.game.units.length; i++)
         {
            if(!this.game.units[i].dead)
            {
               if(!(this.hitType == "unit" && this.hitObject == this.game.units[i]))
               {
                  if(UT.getDist(this.x,this.y,this.game.units[i].x,this.game.units[i].y - 45) < splashSize)
                  {
                     this.cleanExtra();
                     _rot = UT.getRotation(this.x,this.y,this.game.units[i].x,this.game.units[i].y - 45);
                     _pixel = this.game.arena.wall.getPixel32(this.x + UT.xMoveToRot(_rot,10),this.y + UT.yMoveToRot(_rot,10));
                     if(!(Boolean(_pixel) && _pixel.toString(16).substring(0,2) == "ff"))
                     {
                        if(Boolean(this.stats.splash) && this.stats.splash < 80)
                        {
                           this.extra.splashIndirect = true;
                        }
                        this.extra.hitX = this.x;
                        this.extra.hitY = this.y;
                        this.extra.splashMult = this.stats.splashMult;
                        this.game.units[i].status.damage(this.stats.dmg,this.unit,this.stats,this.extra);
                     }
                  }
               }
            }
         }
      }
      
      protected function removeMe() : void
      {
         this.remove = true;
      }
      
      protected function cleanExtra() : void
      {
         var newExtra:* = {};
         newExtra.corpseStick = this.extra.corpseStick;
         newExtra.reflect = this.extra.reflect;
         this.extra = newExtra;
      }
   }
}

